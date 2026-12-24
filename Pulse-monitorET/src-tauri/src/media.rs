//! "Reproduciendo ahora": la música o el video que suena en el PC.
//!
//! Windows tiene un panel multimedia propio (el que aparece al subir el volumen).
//! Las apps que reproducen algo le cuentan qué suena: Spotify, los navegadores
//! (YouTube, YouTube Music, Spotify Web...), el Reproductor multimedia, etc.
//! Aquí leemos eso con la API `GlobalSystemMediaTransportControlsSessionManager`
//! y también la usamos para pausar o cambiar de canción.
//!
//! Todo pasa en un hilo propio: lee cada segundo y atiende los botones al instante.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::models::MediaInfo;

/// Botones del reproductor.
#[derive(Clone, Copy)]
pub enum MediaCommand {
    PlayPause,
    Next,
    Previous,
}

/// Lo último que leyó el hilo. `None` = no suena nada.
#[derive(Default)]
pub struct MediaData {
    pub now_playing: Option<NowPlaying>,
    /// Carátula como `data:image/...;base64,...`, lista para un `<img>`
    pub cover: Option<String>,
}

pub struct NowPlaying {
    pub app: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub is_playing: bool,
    pub can_play_pause: bool,
    pub can_next: bool,
    pub can_previous: bool,
    /// Cambia cada vez que cambia la carátula: React la pide solo entonces
    pub cover_id: u32,
    /// Posición y duración en ticks de Windows (100 ns), si la app las informa
    position: Option<i64>,
    duration: Option<i64>,
    /// Momento (ticks desde 1601) en que la app informó `position`
    position_updated_at: i64,
}

impl NowPlaying {
    /// Arma lo que recibe React. Las apps no avisan la posición cada segundo,
    /// así que si está sonando le sumamos el tiempo que pasó desde su último aviso.
    pub fn to_info(&self) -> MediaInfo {
        let mut position = self.position;
        if let (Some(pos), true) = (position, self.is_playing && self.position_updated_at > 0) {
            let elapsed = (windows_now_ticks() - self.position_updated_at).max(0);
            position = Some(pos + elapsed);
        }
        if let (Some(pos), Some(dur)) = (position, self.duration) {
            position = Some(pos.min(dur));
        }

        MediaInfo {
            app: self.app.clone(),
            title: self.title.clone(),
            artist: self.artist.clone(),
            album: self.album.clone(),
            is_playing: self.is_playing,
            position_ms: position.map(ticks_to_ms),
            duration_ms: self.duration.map(ticks_to_ms),
            can_play_pause: self.can_play_pause,
            can_next: self.can_next,
            can_previous: self.can_previous,
            cover_id: self.cover_id,
        }
    }
}

pub type SharedMedia = Arc<Mutex<MediaData>>;

/// Lo que guarda Tauri: los datos y el canal para mandar los botones al hilo.
pub struct MediaState {
    pub data: SharedMedia,
    pub commands: Mutex<Sender<MediaCommand>>,
}

/// Cada cuánto se vuelve a leer qué suena.
const REFRESH: Duration = Duration::from_secs(1);

/// Lanza el hilo del reproductor y devuelve lo que se comparte con los comandos.
pub fn spawn_media_thread() -> MediaState {
    let data = SharedMedia::default();
    let (tx, rx) = mpsc::channel();

    let shared = data.clone();
    thread::spawn(move || run(shared, rx));

    MediaState { data, commands: Mutex::new(tx) }
}

#[cfg(windows)]
fn run(shared: SharedMedia, commands: Receiver<MediaCommand>) {
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

    // Las APIs modernas de Windows (WinRT) piden inicializar COM en cada hilo
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };

    let Some(manager) = win::manager() else { return };
    let mut cover = win::CoverCache::default();

    loop {
        // Esperamos un botón hasta 1 s; si no llega ninguno, simplemente refrescamos
        match commands.recv_timeout(REFRESH) {
            Ok(command) => {
                win::send_command(&manager, command);
                // Darle un instante a la app para que cambie de estado antes de leerla
                thread::sleep(Duration::from_millis(250));
            }
            Err(RecvTimeoutError::Timeout) if !crate::island::is_on_screen() => continue, // nadie lo ve
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }

        let now_playing = win::read(&manager, &mut cover);
        if let Ok(mut guard) = shared.lock() {
            guard.cover = now_playing.as_ref().and_then(|_| cover.data_url.clone());
            guard.now_playing = now_playing;
        }
    }
}

#[cfg(not(windows))]
fn run(_shared: SharedMedia, _commands: Receiver<MediaCommand>) {}

#[cfg(windows)]
mod win {
    use base64::Engine;
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSession as Session,
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    };
    use windows::Storage::Streams::{DataReader, IRandomAccessStreamReference};

    use super::{MediaCommand, NowPlaying};

    /// Carátulas de más de 4 MB no valen la pena (ninguna app normal manda algo así).
    const MAX_COVER_BYTES: u32 = 4 * 1024 * 1024;
    /// Cuántas veces reintentar una carátula que todavía no llegó.
    const COVER_RETRIES: u8 = 5;

    pub fn manager() -> Option<Manager> {
        Manager::RequestAsync().ok()?.get().ok()
    }

    /// La carátula se lee solo cuando cambia la canción, no cada segundo.
    #[derive(Default)]
    pub struct CoverCache {
        /// app + título + artista de la canción de la carátula guardada
        key: String,
        pub data_url: Option<String>,
        id: u32,
        retries_left: u8,
    }

    pub fn read(manager: &Manager, cover: &mut CoverCache) -> Option<NowPlaying> {
        let session = manager.GetCurrentSession().ok()?;
        let props = session.TryGetMediaPropertiesAsync().ok()?.get().ok()?;

        let title = props.Title().map(|s| s.to_string_lossy()).unwrap_or_default();
        if title.trim().is_empty() {
            return None; // la app está abierta pero no hay nada cargado
        }
        let artist = props.Artist().map(|s| s.to_string_lossy()).unwrap_or_default();
        let album = props.AlbumTitle().map(|s| s.to_string_lossy()).unwrap_or_default();
        let app_id = session.SourceAppUserModelId().map(|s| s.to_string_lossy()).unwrap_or_default();

        // Carátula: nueva canción → leerla; si todavía no llegó, reintentar unas veces
        let key = format!("{app_id}\n{title}\n{artist}");
        if key != cover.key {
            cover.key = key;
            cover.data_url = None;
            cover.retries_left = COVER_RETRIES;
        }
        if cover.data_url.is_none() && cover.retries_left > 0 {
            cover.retries_left -= 1;
            if let Some(url) = props.Thumbnail().ok().and_then(|t| read_cover(&t)) {
                cover.data_url = Some(url);
                cover.id = cover.id.wrapping_add(1).max(1);
            }
        }

        let (is_playing, can_play_pause, can_next, can_previous) = playback(&session);
        let (position, duration, position_updated_at) = timeline(&session);

        Some(NowPlaying {
            app: friendly_app_name(&app_id),
            title,
            artist,
            album,
            is_playing,
            can_play_pause,
            can_next,
            can_previous,
            cover_id: if cover.data_url.is_some() { cover.id } else { 0 },
            position,
            duration,
            position_updated_at,
        })
    }

    /// ¿Está sonando? ¿Y qué botones acepta la app?
    fn playback(session: &Session) -> (bool, bool, bool, bool) {
        let Ok(info) = session.GetPlaybackInfo() else { return (false, false, false, false) };
        let playing = info.PlaybackStatus().map(|s| s == Status::Playing).unwrap_or(false);
        let Ok(controls) = info.Controls() else { return (playing, false, false, false) };
        (
            playing,
            controls.IsPlayPauseToggleEnabled().unwrap_or(false),
            controls.IsNextEnabled().unwrap_or(false),
            controls.IsPreviousEnabled().unwrap_or(false),
        )
    }

    /// Posición, duración y cuándo informó la app la posición (todo en ticks de 100 ns).
    fn timeline(session: &Session) -> (Option<i64>, Option<i64>, i64) {
        let Ok(t) = session.GetTimelineProperties() else { return (None, None, 0) };
        let start = t.StartTime().map(|d| d.Duration).unwrap_or(0);
        let end = t.EndTime().map(|d| d.Duration).unwrap_or(0);
        let position = t.Position().map(|d| d.Duration).unwrap_or(0);
        let updated = t.LastUpdatedTime().map(|d| d.UniversalTime).unwrap_or(0);

        let duration = end - start;
        if duration <= 0 {
            return (None, None, 0); // la app no informa la duración (ej: transmisiones en vivo)
        }
        (Some((position - start).max(0)), Some(duration), updated)
    }

    /// Lee la carátula y la convierte en `data:image/...;base64,...`.
    fn read_cover(reference: &IRandomAccessStreamReference) -> Option<String> {
        let stream = reference.OpenReadAsync().ok()?.get().ok()?;
        let size = u32::try_from(stream.Size().ok()?).ok()?;
        if size == 0 || size > MAX_COVER_BYTES {
            return None;
        }
        let content_type = stream
            .ContentType()
            .map(|s| s.to_string_lossy())
            .ok()
            .filter(|s| s.starts_with("image/"))
            .unwrap_or_else(|| "image/png".into());

        let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0).ok()?).ok()?;
        let loaded = reader.LoadAsync(size).ok()?.get().ok()?;
        let mut bytes = vec![0u8; loaded as usize];
        reader.ReadBytes(&mut bytes).ok()?;

        let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
        Some(format!("data:{content_type};base64,{encoded}"))
    }

    pub fn send_command(manager: &Manager, command: MediaCommand) {
        let Ok(session) = manager.GetCurrentSession() else { return };
        let operation = match command {
            MediaCommand::PlayPause => session.TryTogglePlayPauseAsync(),
            MediaCommand::Next => session.TrySkipNextAsync(),
            MediaCommand::Previous => session.TrySkipPreviousAsync(),
        };
        if let Err(e) = operation.and_then(|op| op.get()) {
            eprintln!("el reproductor no aceptó el botón: {e}");
        }
    }

    /// "Spotify.exe" → "Spotify", "Brave" → "Brave", etc.
    /// Windows da un identificador interno de la app, no siempre su nombre.
    fn friendly_app_name(app_id: &str) -> String {
        let lower = app_id.to_lowercase();
        let known = [
            ("spotify", "Spotify"),
            ("brave", "Brave"),
            ("chrome", "Chrome"),
            ("msedge", "Edge"),
            ("microsoftedge", "Edge"),
            ("firefox", "Firefox"),
            ("308046b0af4a39cb", "Firefox"),
            ("opera", "Opera"),
            ("zunemusic", "Reproductor multimedia"),
            ("applemusic", "Apple Music"),
            ("vlc", "VLC"),
            ("discord", "Discord"),
        ];
        if let Some((_, name)) = known.iter().find(|(needle, _)| lower.contains(needle)) {
            return (*name).to_string();
        }

        // Desconocida: quedarnos con lo más legible ("C:\...\App.exe" → "App")
        let name = app_id.rsplit(['\\', '/']).next().unwrap_or(app_id);
        let name = name.split('!').next().unwrap_or(name);
        let name = name.strip_suffix(".exe").or_else(|| name.strip_suffix(".EXE")).unwrap_or(name);
        if name.is_empty() { "Reproductor".into() } else { name.to_string() }
    }
}

/// Ahora, en ticks de 100 ns desde 1601 (el formato de fecha de Windows).
fn windows_now_ticks() -> i64 {
    /// Segundos entre 1601-01-01 y 1970-01-01
    const EPOCH_DIFF_SECS: i64 = 11_644_473_600;
    let since_unix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    (since_unix.as_secs() as i64 + EPOCH_DIFF_SECS) * 10_000_000 + since_unix.subsec_nanos() as i64 / 100
}

fn ticks_to_ms(ticks: i64) -> u64 {
    (ticks.max(0) / 10_000) as u64
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    /// Muestra lo que suena ahora: `cargo test media -- --nocapture`
    #[test]
    fn print_now_playing() {
        let state = spawn_media_thread();
        thread::sleep(Duration::from_millis(2500));
        let data = state.data.lock().unwrap();
        match &data.now_playing {
            Some(np) => {
                let info = np.to_info();
                println!(
                    "{} | {} — {} ({}) | sonando: {} | {:?}/{:?} ms | botones: {} {} {} | carátula: {} bytes",
                    info.app,
                    info.title,
                    info.artist,
                    info.album,
                    info.is_playing,
                    info.position_ms,
                    info.duration_ms,
                    info.can_previous,
                    info.can_play_pause,
                    info.can_next,
                    data.cover.as_ref().map_or(0, |c| c.len())
                );
            }
            None => println!("No suena nada"),
        }
    }

    /// Aprieta reproducir/pausar en lo que esté sonando y muestra si cambió.
    /// Ignorado por defecto porque toca tu reproductor: `cargo test media -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn toggle_play_pause() {
        let state = spawn_media_thread();
        let playing = || {
            let data = state.data.lock().unwrap();
            data.now_playing.as_ref().map(|np| np.is_playing)
        };

        thread::sleep(Duration::from_millis(2500));
        let before = playing();
        state.commands.lock().unwrap().send(MediaCommand::PlayPause).unwrap();
        thread::sleep(Duration::from_millis(1500));
        println!("sonando antes: {before:?} → después: {:?}", playing());
    }
}
