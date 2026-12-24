//! Espectro de la música para la isla cerrada en modo "Música".
//!
//! Windows deja "escuchar" lo que sale por los parlantes sin usar el micrófono
//! (WASAPI en modo *loopback*). Un hilo toma ese sonido, calcula cuánta fuerza
//! tiene cada frecuencia (de graves a agudos) y se lo manda a React unas 30 veces
//! por segundo. El audio no se guarda ni sale del PC: solo se usan esos niveles.
//!
//! Solo trabaja mientras React lo pide (modo Música, isla cerrada y algo sonando) y la isla se ve.

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::AppHandle;

/// Cuántas barras tiene el espectro (las mismas que dibuja IslandMusic.tsx).
const BARS: usize = 20;
const SAMPLE_RATE: u32 = 48_000;
/// Muestras por análisis (~43 ms de sonido). Tiene que ser potencia de 2.
const FFT_SIZE: usize = 2048;

/// Frecuencias de la primera y la última barra, en Hz.
const MIN_FREQ: f32 = 80.0;
const MAX_FREQ: f32 = 12_000.0;
/// La música tiene mucha más fuerza en los graves. Este empujón a los agudos
/// (dB por octava) hace que se muevan todas las barras y no solo las primeras.
const TILT_DB_PER_OCTAVE: f32 = 3.0;
/// Diferencia en dB entre una barra llena y una vacía.
const RANGE_DB: f32 = 45.0;
/// Las barras se ajustan al volumen de lo que suena, pero más bajo que esto
/// se considera silencio (si no, se amplificaría el ruido de fondo).
const QUIET_DB: f32 = -45.0;
/// Cuánto baja por análisis la referencia de volumen cuando la música se calma.
const PEAK_DECAY_DB: f32 = 0.15;

/// true mientras React muestra el espectro.
static ENABLED: AtomicBool = AtomicBool::new(false);

pub fn set_enabled(enabled: bool) {
    ENABLED.store(enabled, Ordering::SeqCst);
}

/// Lanza el hilo del espectro.
#[cfg(windows)]
pub fn spawn_spectrum_thread(app: AppHandle) {
    std::thread::spawn(move || win::run(app));
}

#[cfg(not(windows))]
pub fn spawn_spectrum_thread(_app: AppHandle) {}

/// Convierte el sonido en el nivel (0 a 100) de cada barra.
struct Analyzer {
    /// Las últimas FFT_SIZE muestras
    samples: Vec<f32>,
    /// Suaviza los bordes de cada trozo de sonido (ventana de Hann)
    window: Vec<f32>,
    /// Nivel actual de cada barra, de 0 a 1
    levels: [f32; BARS],
    /// Lo más fuerte que sonó hace poco: equivale a una barra llena
    peak_db: f32,
}

impl Analyzer {
    fn new() -> Self {
        let step = std::f32::consts::TAU / FFT_SIZE as f32;
        Self {
            samples: vec![0.0; FFT_SIZE],
            window: (0..FFT_SIZE).map(|i| 0.5 - 0.5 * (i as f32 * step).cos()).collect(),
            levels: [0.0; BARS],
            peak_db: QUIET_DB,
        }
    }

    /// Agrega sonido nuevo y se queda solo con lo más reciente.
    fn push(&mut self, new: &[f32]) {
        self.samples.extend_from_slice(new);
        let extra = self.samples.len() - FFT_SIZE;
        self.samples.drain(..extra);
    }

    fn analyze(&mut self) -> [u8; BARS] {
        let mut re: Vec<f32> = self.samples.iter().zip(&self.window).map(|(s, w)| s * w).collect();
        let mut im = vec![0.0; FFT_SIZE];
        fft(&mut re, &mut im);

        // Cada barra abarca un rango de frecuencias, repartidas por octavas como las oye el oído
        let octaves_per_bar = (MAX_FREQ / MIN_FREQ).log2() / BARS as f32;
        let bin_at = |bar: usize| {
            let freq = MIN_FREQ * (bar as f32 * octaves_per_bar).exp2();
            (freq * FFT_SIZE as f32 / SAMPLE_RATE as f32) as usize
        };
        let bars_db: [f32; BARS] = std::array::from_fn(|bar| {
            let from = bin_at(bar);
            let to = bin_at(bar + 1).max(from + 1);
            let loudest = (from..to).map(|i| re[i].hypot(im[i])).fold(0.0, f32::max);
            let amplitude = loudest * 4.0 / FFT_SIZE as f32; // 1.0 = un tono a todo volumen
            20.0 * amplitude.max(1e-9).log10() + TILT_DB_PER_OCTAVE * octaves_per_bar * bar as f32
        });

        let loudest_bar = bars_db.iter().copied().fold(QUIET_DB, f32::max);
        self.peak_db = loudest_bar.max(self.peak_db - PEAK_DECAY_DB);

        for (level, db) in self.levels.iter_mut().zip(bars_db) {
            let target = (1.0 + (db - self.peak_db) / RANGE_DB).clamp(0.0, 1.0);
            // Suben rápido con el golpe y bajan más lento, como un ecualizador
            let speed = if target > *level { 0.7 } else { 0.25 };
            *level += (target - *level) * speed;
        }
        self.levels.map(|level| (level * 100.0).round() as u8)
    }
}

/// Transformada rápida de Fourier (radix-2): pasa de muestras de sonido a frecuencias.
/// El largo de `re` e `im` tiene que ser el mismo y potencia de 2.
fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }

    let mut size = 2;
    while size <= n {
        let half = size / 2;
        for k in 0..half {
            let (sin, cos) = (-std::f32::consts::TAU * k as f32 / size as f32).sin_cos();
            for a in (k..n).step_by(size) {
                let b = a + half;
                let (tr, ti) = (re[b] * cos - im[b] * sin, re[b] * sin + im[b] * cos);
                (re[b], im[b]) = (re[a] - tr, im[a] - ti);
                (re[a], im[a]) = (re[a] + tr, im[a] + ti);
            }
        }
        size *= 2;
    }
}

#[cfg(windows)]
mod win {
    use std::sync::atomic::Ordering;
    use std::thread;
    use std::time::{Duration, Instant};

    use tauri::{AppHandle, Emitter};
    use windows::Win32::Media::Audio::{
        AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
        AUDCLNT_STREAMFLAGS_LOOPBACK, AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, IAudioCaptureClient,
        IAudioClient, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, WAVEFORMATEX, eConsole, eRender,
    };
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    };
    use windows::core::Result;

    use super::{Analyzer, ENABLED, SAMPLE_RATE};

    /// Evento con el nivel de cada barra (lo escucha IslandMusic.tsx).
    const SPECTRUM_EVENT: &str = "spectrum";
    /// Cada cuánto se manda el espectro: 30 veces por segundo, fijas.
    const FRAME: Duration = Duration::from_nanos(1_000_000_000 / 30);
    /// Cada cuánto se revisa si hay que empezar, cuando está apagado.
    const IDLE: Duration = Duration::from_millis(150);
    /// Cada cuánto se revisa si cambiaron los parlantes (ej: conectaste audífonos).
    const DEVICE_CHECK: Duration = Duration::from_secs(2);
    /// Espera antes de reintentar si no se pudo abrir el audio.
    const RETRY: Duration = Duration::from_secs(1);
    /// "Muestras en decimales" (WAVE_FORMAT_IEEE_FLOAT de mmreg.h)
    const FORMAT_FLOAT: u16 = 3;

    pub fn run(app: AppHandle) {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };

        let mut capture: Option<Loopback> = None;
        let mut analyzer = Analyzer::new();
        let mut device_checked = Instant::now();
        let mut new_samples = Vec::new();
        let mut next_frame = Instant::now();

        loop {
            if !ENABLED.load(Ordering::SeqCst) || !crate::island::is_on_screen() {
                if capture.take().is_some() {
                    analyzer = Analyzer::new(); // la próxima vez se parte de cero
                }
                thread::sleep(IDLE);
                continue;
            }

            if device_checked.elapsed() > DEVICE_CHECK {
                device_checked = Instant::now();
                if capture.as_ref().is_some_and(|c| !c.is_current_device()) {
                    capture = None;
                }
            }

            let Some(loopback) = &capture else {
                match Loopback::open() {
                    Ok(opened) => capture = Some(opened),
                    Err(e) => {
                        eprintln!("no se pudo escuchar el audio del PC: {e}");
                        thread::sleep(RETRY);
                    }
                }
                continue;
            };

            // Descontamos lo que tardó el cuadro anterior, para no alejarnos de 30 por segundo
            let now = Instant::now();
            thread::sleep(next_frame.saturating_duration_since(now));
            next_frame = next_frame.max(now) + FRAME;

            new_samples.clear();
            if let Err(e) = loopback.read(&mut new_samples) {
                eprintln!("se cortó el audio del PC: {e}");
                capture = None; // ej: se desconectaron los audífonos; se abre de nuevo
                continue;
            }
            if new_samples.is_empty() {
                // Si ninguna app usa los parlantes, Windows no manda nada: es silencio
                new_samples.resize((SAMPLE_RATE as u128 * FRAME.as_millis() / 1000) as usize, 0.0);
            }
            analyzer.push(&new_samples);
            if let Err(e) = app.emit(SPECTRUM_EVENT, analyzer.analyze()) {
                eprintln!("no se pudo mandar el espectro: {e}");
            }
        }
    }

    /// Lo que está saliendo por los parlantes predeterminados.
    struct Loopback {
        device_id: String,
        /// Mientras exista, Windows sigue mandando audio a `capture`
        _client: IAudioClient,
        capture: IAudioCaptureClient,
    }

    impl Loopback {
        fn open() -> Result<Self> {
            /// Audio que Windows guarda hasta que lo leamos: 200 ms, en unidades de 100 ns
            const BUFFER: i64 = 2_000_000;

            // Pedimos un solo canal en decimales; Windows convierte el formato de los parlantes
            let format = WAVEFORMATEX {
                wFormatTag: FORMAT_FLOAT,
                nChannels: 1,
                nSamplesPerSec: SAMPLE_RATE,
                nAvgBytesPerSec: SAMPLE_RATE * 4,
                nBlockAlign: 4,
                wBitsPerSample: 32,
                cbSize: 0,
            };
            let flags = AUDCLNT_STREAMFLAGS_LOOPBACK
                | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;

            let device = default_device()?;
            unsafe {
                let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
                client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, BUFFER, 0, &format, None)?;
                let capture: IAudioCaptureClient = client.GetService()?;
                client.Start()?;
                Ok(Self { device_id: device_id(&device)?, _client: client, capture })
            }
        }

        /// ¿Siguen siendo estos los parlantes predeterminados?
        fn is_current_device(&self) -> bool {
            default_device().and_then(|d| device_id(&d)).is_ok_and(|id| id == self.device_id)
        }

        /// Agrega a `out` todo el audio que llegó desde la última lectura.
        fn read(&self, out: &mut Vec<f32>) -> Result<()> {
            unsafe {
                while self.capture.GetNextPacketSize()? > 0 {
                    let mut data = std::ptr::null_mut();
                    let (mut frames, mut flags) = (0u32, 0u32);
                    self.capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;

                    let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
                    if silent || data.is_null() {
                        out.resize(out.len() + frames as usize, 0.0);
                    } else {
                        out.extend_from_slice(std::slice::from_raw_parts(data as *const f32, frames as usize));
                    }
                    self.capture.ReleaseBuffer(frames)?;
                }
            }
            Ok(())
        }
    }

    fn default_device() -> Result<IMMDevice> {
        unsafe {
            let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            devices.GetDefaultAudioEndpoint(eRender, eConsole)
        }
    }

    fn device_id(device: &IMMDevice) -> Result<String> {
        unsafe {
            let raw = device.GetId()?;
            let id = raw.to_string().unwrap_or_default();
            CoTaskMemFree(Some(raw.as_ptr() as *const _)); // el texto lo reservó Windows
            Ok(id)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// Muestra el espectro de lo que suena ahora: `cargo test spectrum -- --ignored --nocapture`
        #[test]
        #[ignore]
        fn print_spectrum() {
            let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            let loopback = Loopback::open().expect("no se pudo abrir el audio");
            assert!(loopback.is_current_device());
            let mut analyzer = Analyzer::new();
            for _ in 0..60 {
                thread::sleep(FRAME);
                let mut samples = Vec::new();
                loopback.read(&mut samples).expect("no se pudo leer el audio");
                analyzer.push(&samples);
                println!("{:5} muestras  {:3?}", samples.len(), analyzer.analyze());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(freq: f32, volume: f32) -> Vec<f32> {
        (0..FFT_SIZE)
            .map(|i| volume * (std::f32::consts::TAU * freq * i as f32 / SAMPLE_RATE as f32).sin())
            .collect()
    }

    fn settle(samples: &[f32]) -> [u8; BARS] {
        let mut analyzer = Analyzer::new();
        for _ in 0..30 {
            analyzer.push(samples);
            analyzer.analyze();
        }
        analyzer.analyze()
    }

    fn loudest(bars: [u8; BARS]) -> usize {
        (0..BARS).max_by_key(|&i| bars[i]).unwrap()
    }

    #[test]
    fn silence_is_flat() {
        assert_eq!(settle(&[0.0; FFT_SIZE]), [0; BARS]);
    }

    #[test]
    fn bars_go_from_bass_to_treble() {
        let (bass, mid, treble) = (settle(&tone(100.0, 0.5)), settle(&tone(1000.0, 0.5)), settle(&tone(9000.0, 0.5)));
        assert!(loudest(bass) < 3, "{bass:?}");
        assert!((9..12).contains(&loudest(mid)), "{mid:?}");
        assert!(loudest(treble) > 16, "{treble:?}");
    }

    #[test]
    fn low_volume_still_fills_the_bars() {
        let bars = settle(&tone(1000.0, 0.03));
        assert!(bars[loudest(bars)] > 90, "{bars:?}");
    }
}
