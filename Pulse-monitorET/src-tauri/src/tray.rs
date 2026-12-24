//! Ícono en la bandeja del sistema (los íconos ocultos junto al reloj de Windows).
//!
//! - Clic izquierdo: muestra u oculta la isla.
//! - Clic derecho: menú con "Mostrar / ocultar isla", "Volver arriba al centro",
//!   el submenú "Modo" (qué muestra la isla cerrada: especificaciones del PC o música),
//!   el submenú "Modo isla" (superpuesta a las demás ventanas o pegada al escritorio),
//!   "Mostrar en la isla abierta" (qué secciones se ven),
//!   el submenú "Fondo" (negro, semi-transparente o la carátula de lo que suena), "Iniciar con Windows",
//!   "Buscar actualizaciones" y "Salir".

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};
use tauri_plugin_autostart::ManagerExt;

/// IDs para saber qué opción del menú se eligió.
const MENU_TOGGLE: &str = "toggle";
const MENU_RESET_POSITION: &str = "reset-position";
const MENU_AUTOSTART: &str = "autostart";

/// Secciones de la isla abierta que se pueden ocultar. Los IDs son los mismos
/// que usa React (IslandExpanded.tsx); en el menú van con el prefijo "section:".
const SECTIONS: [(&str, &str); 8] = [
    ("cpu", "CPU"),
    ("memory", "Memoria"),
    ("gpu", "GPU"),
    ("network", "Red"),
    ("player", "Reproductor"),
    ("cores", "Uso por hilo"),
    ("disks", "Discos"),
    ("processes", "Procesos"),
];
const SECTION_PREFIX: &str = "section:";

/// Evento que le avisa a React que se mostró u ocultó una sección.
const SECTION_EVENT: &str = "section-toggled";

/// Payload de SECTION_EVENT.
#[derive(Clone, serde::Serialize)]
struct SectionToggled {
    id: String,
    visible: bool,
}

/// Las casillas del submenú "Mostrar en la isla abierta".
pub struct SectionsMenu(Vec<(&'static str, CheckMenuItem<Wry>)>);

impl SectionsMenu {
    /// Marca todas las secciones menos las de `hidden` (React lo llama al arrancar).
    pub fn sync(&self, hidden: &[String]) -> tauri::Result<()> {
        for (id, item) in &self.0 {
            item.set_checked(!hidden.iter().any(|h| h == id))?;
        }
        Ok(())
    }
}
const MENU_UPDATE: &str = "check-update";
const MENU_QUIT: &str = "quit";

/// Fondos posibles de la isla abierta. Los mismos textos usa React (Island.tsx).
pub const BACKGROUND_SOLID: &str = "solid";
pub const BACKGROUND_TRANSLUCENT: &str = "translucent";
/// La carátula de la música que suena, de fondo de la isla abierta
pub const BACKGROUND_COVER: &str = "cover";

/// Evento que le avisa a React que se eligió otro fondo en el menú.
const BACKGROUND_EVENT: &str = "background-changed";

/// Las dos opciones del submenú "Fondo". Las guardamos para poder marcar
/// o desmarcar la casilla (✓) desde cualquier parte.
pub struct BackgroundMenu {
    solid: CheckMenuItem<Wry>,
    translucent: CheckMenuItem<Wry>,
    cover: CheckMenuItem<Wry>,
}

impl BackgroundMenu {
    /// Deja marcada solo la opción del fondo `mode`.
    pub fn select(&self, mode: &str) -> tauri::Result<()> {
        self.solid.set_checked(mode == BACKGROUND_SOLID)?;
        self.translucent.set_checked(mode == BACKGROUND_TRANSLUCENT)?;
        self.cover.set_checked(mode == BACKGROUND_COVER)?;
        Ok(())
    }
}

/// Qué muestra la isla cerrada. Los mismos textos usa React (Island.tsx).
pub const MODE_SPECS: &str = "specs";
pub const MODE_MUSIC: &str = "music";

/// Evento que le avisa a React que se eligió otro modo en el menú.
const MODE_EVENT: &str = "mode-changed";

/// Las dos opciones del submenú "Modo".
pub struct ModeMenu {
    specs: CheckMenuItem<Wry>,
    music: CheckMenuItem<Wry>,
}

impl ModeMenu {
    /// Deja marcada solo la opción `mode`.
    pub fn select(&self, mode: &str) -> tauri::Result<()> {
        self.specs.set_checked(mode == MODE_SPECS)?;
        self.music.set_checked(mode == MODE_MUSIC)?;
        Ok(())
    }
}

/// Dónde vive la isla: encima de todas las ventanas o pegada al escritorio (ver desktop.rs).
/// Los mismos textos usa React (Island.tsx).
pub const LAYER_OVERLAY: &str = "overlay";
pub const LAYER_DESKTOP: &str = "desktop";

/// Evento que le avisa a React que se eligió otro "Modo isla", para que lo recuerde.
const LAYER_EVENT: &str = "layer-changed";

/// Las dos opciones del submenú "Modo isla".
pub struct LayerMenu {
    overlay: CheckMenuItem<Wry>,
    desktop: CheckMenuItem<Wry>,
}

impl LayerMenu {
    /// Deja marcada solo la opción `layer`.
    pub fn select(&self, layer: &str) -> tauri::Result<()> {
        self.overlay.set_checked(layer == LAYER_OVERLAY)?;
        self.desktop.set_checked(layer == LAYER_DESKTOP)?;
        Ok(())
    }
}

pub fn create_tray(app: &AppHandle) -> tauri::Result<()> {
    let toggle = MenuItem::with_id(app, MENU_TOGGLE, "Mostrar / ocultar isla", true, None::<&str>)?;
    let reset_item =
        MenuItem::with_id(app, MENU_RESET_POSITION, "Volver arriba al centro", true, None::<&str>)?;

    // Submenú "Modo": qué muestra la isla cerrada. React avisa al arrancar cuál estaba elegido.
    let specs =
        CheckMenuItem::with_id(app, MODE_SPECS, "Especificaciones del PC", true, true, None::<&str>)?;
    let music = CheckMenuItem::with_id(app, MODE_MUSIC, "Música", true, false, None::<&str>)?;
    let mode = Submenu::with_items(app, "Modo", true, &[&specs, &music])?;

    // Submenú "Modo isla": encima de todo o pegada al escritorio
    let overlay = CheckMenuItem::with_id(app, LAYER_OVERLAY, "Superpuesta", true, true, None::<&str>)?;
    let desktop = CheckMenuItem::with_id(app, LAYER_DESKTOP, "Escritorio", true, false, None::<&str>)?;
    let layer = Submenu::with_items(app, "Modo isla", true, &[&overlay, &desktop])?;

    // Submenú "Fondo": casillas en vez de botones normales, para que se vea cuál está activo.
    // Empieza en semi-transparente; React avisa al arrancar cuál había elegido el usuario.
    let solid = CheckMenuItem::with_id(app, BACKGROUND_SOLID, "Negro", true, false, None::<&str>)?;
    let translucent = CheckMenuItem::with_id(
        app,
        BACKGROUND_TRANSLUCENT,
        "Semi-transparente",
        true,
        true,
        None::<&str>,
    )?;
    let cover = CheckMenuItem::with_id(
        app,
        BACKGROUND_COVER,
        "Miniatura del reproductor",
        true,
        false,
        None::<&str>,
    )?;
    let background = Submenu::with_items(app, "Fondo", true, &[&solid, &translucent, &cover])?;

    // Submenú "Mostrar en la isla abierta": una casilla por sección, todas marcadas al principio.
    // React avisa al arrancar cuáles había ocultado el usuario (set_hidden_sections).
    let mut section_items = Vec::new();
    for (id, label) in SECTIONS {
        let item = CheckMenuItem::with_id(app, format!("{SECTION_PREFIX}{id}"), label, true, true, None::<&str>)?;
        section_items.push((id, item));
    }
    let section_refs: Vec<&dyn tauri::menu::IsMenuItem<Wry>> =
        section_items.iter().map(|(_, item)| item as &dyn tauri::menu::IsMenuItem<Wry>).collect();
    let sections = Submenu::with_items(app, "Mostrar en la isla abierta", true, &section_refs)?;

    // Casilla "Iniciar con Windows": marcada si ya está registrada para arrancar sola
    let autostart_enabled = app.autolaunch().is_enabled().unwrap_or(false);
    let autostart = CheckMenuItem::with_id(
        app,
        MENU_AUTOSTART,
        "Iniciar con Windows",
        true,
        autostart_enabled,
        None::<&str>,
    )?;

    let separator = PredefinedMenuItem::separator(app)?;
    let update = MenuItem::with_id(app, MENU_UPDATE, "Buscar actualizaciones", true, None::<&str>)?;
    let separator_2 = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, MENU_QUIT, "Salir", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &toggle,
            &reset_item,
            &mode,
            &layer,
            &background,
            &sections,
            &autostart,
            &separator,
            &update,
            &separator_2,
            &quit,
        ],
    )?;

    // Tauri guarda las casillas para usarlas en set_mode, set_layer y set_background (commands.rs)
    app.manage(ModeMenu { specs, music });
    app.manage(LayerMenu { overlay, desktop });
    app.manage(BackgroundMenu { solid, translucent, cover });
    app.manage(SectionsMenu(section_items));

    let mut builder = TrayIconBuilder::with_id("main")
        .tooltip("Pulse Monitor")
        .menu(&menu)
        // El menú solo aparece con clic derecho; el izquierdo lo usamos para mostrar/ocultar
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id.as_ref() {
            MENU_TOGGLE => toggle_island(app),
            MENU_RESET_POSITION => reset_position(app),
            mode @ (BACKGROUND_SOLID | BACKGROUND_TRANSLUCENT | BACKGROUND_COVER) => change_background(app, mode),
            mode @ (MODE_SPECS | MODE_MUSIC) => change_mode(app, mode),
            layer @ (LAYER_OVERLAY | LAYER_DESKTOP) => change_layer(app, layer),
            MENU_AUTOSTART => toggle_autostart(app, &autostart),
            MENU_UPDATE => crate::updater::check_for_updates(app.clone()),
            MENU_QUIT => app.exit(0),
            id if id.starts_with(SECTION_PREFIX) => toggle_section(app, &id[SECTION_PREFIX.len()..]),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_island(tray.app_handle());
            }
        });

    // Usamos el mismo ícono de la app (src-tauri/icons)
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;
    Ok(())
}

/// Se eligió un fondo en el menú: marcar la casilla correcta y avisarle a React.
fn change_background(app: &AppHandle, mode: &str) {
    // Windows invierte la casilla al hacer clic: si se clickea la que ya estaba
    // marcada se desmarcaría, así que la dejamos bien marcada a mano.
    if let Err(e) = app.state::<BackgroundMenu>().select(mode) {
        eprintln!("no se pudo marcar el fondo en el menú: {e}");
    }
    if let Err(e) = app.emit(BACKGROUND_EVENT, mode) {
        eprintln!("no se pudo avisar el cambio de fondo: {e}");
    }
}

/// Se eligió un modo en el menú: igual que el fondo, marcar la casilla y avisarle a React.
fn change_mode(app: &AppHandle, mode: &str) {
    if let Err(e) = app.state::<ModeMenu>().select(mode) {
        eprintln!("no se pudo marcar el modo en el menú: {e}");
    }
    if let Err(e) = app.emit(MODE_EVENT, mode) {
        eprintln!("no se pudo avisar el cambio de modo: {e}");
    }
}

/// Se eligió un "Modo isla" en el menú: marcar la casilla, aplicarlo y avisarle a React.
fn change_layer(app: &AppHandle, layer: &str) {
    if let Err(e) = app.state::<LayerMenu>().select(layer) {
        eprintln!("no se pudo marcar el modo isla en el menú: {e}");
    }
    if let Some(window) = app.get_webview_window("main")
        && let Err(e) = crate::island::set_on_desktop(&window, layer == LAYER_DESKTOP)
    {
        eprintln!("no se pudo cambiar el modo isla: {e}");
    }
    if let Err(e) = app.emit(LAYER_EVENT, layer) {
        eprintln!("no se pudo avisar el cambio de modo isla: {e}");
    }
}

/// Se marcó o desmarcó una sección: avisarle a React para que la muestre u oculte.
/// Windows ya invirtió la casilla al hacer clic, así que leemos cómo quedó.
fn toggle_section(app: &AppHandle, id: &str) {
    let menu = app.state::<SectionsMenu>();
    let Some((id, item)) = menu.0.iter().find(|(section, _)| *section == id) else { return };
    let visible = item.is_checked().unwrap_or(true);

    let payload = SectionToggled { id: (*id).to_string(), visible };
    if let Err(e) = app.emit(SECTION_EVENT, payload) {
        eprintln!("no se pudo avisar el cambio de sección: {e}");
    }
}

/// Activa o desactiva "Iniciar con Windows" y deja la casilla igual que el registro.
fn toggle_autostart(app: &AppHandle, item: &CheckMenuItem<Wry>) {
    let autolaunch = app.autolaunch();
    let enabled = autolaunch.is_enabled().unwrap_or(false);

    let result = if enabled { autolaunch.disable() } else { autolaunch.enable() };
    if let Err(e) = result {
        eprintln!("no se pudo cambiar el inicio con Windows: {e}");
    }

    // Windows ya invirtió la casilla al hacer clic; la ajustamos a lo que de verdad quedó
    let now_enabled = autolaunch.is_enabled().unwrap_or(false);
    if let Err(e) = item.set_checked(now_enabled) {
        eprintln!("no se pudo marcar la casilla de inicio con Windows: {e}");
    }
}

/// Muestra la isla y la pone al frente. Se usa cuando alguien abre la app
/// otra vez mientras ya estaba abierta (ver lib.rs).
pub fn show_island(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else { return };

    crate::tray_stats::set_island_hidden(false);
    let result = window.show().and_then(|_| {
        // Pegada al escritorio no pasa adelante: no quitarle el foco a la app que se está usando
        if crate::island::is_on_desktop() { Ok(()) } else { window.set_focus() }
    });
    if let Err(e) = result {
        eprintln!("no se pudo mostrar la isla: {e}");
    }
}

/// Devuelve la isla arriba al centro del monitor donde está ahora (no salta al principal).
/// Útil si la moviste y la perdiste de vista.
fn reset_position(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else { return };

    crate::tray_stats::set_island_hidden(false);
    if let Err(e) = crate::island::place_top_center_current_monitor(&window).and_then(|_| window.show()) {
        eprintln!("no se pudo mover la isla: {e}");
    }
}

/// Si la isla está visible la oculta, y si está oculta la muestra.
/// Oculta, CPU/RAM/GPU pasan a la bandeja como íconos con números (ver tray_stats.rs).
fn toggle_island(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else { return };

    let hide = window.is_visible().unwrap_or(false);
    crate::tray_stats::set_island_hidden(hide);
    let result = if hide { window.hide() } else { window.show() };

    if let Err(e) = result {
        eprintln!("no se pudo mostrar/ocultar la isla: {e}");
    }
}
