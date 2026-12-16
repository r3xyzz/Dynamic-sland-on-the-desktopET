//! Ícono en la bandeja del sistema (los íconos ocultos junto al reloj de Windows).
//!
//! - Clic izquierdo: muestra u oculta la isla.
//! - Clic derecho: menú con "Mostrar / ocultar isla", "Volver arriba al centro" y "Salir".

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

/// IDs para saber qué opción del menú se eligió.
const MENU_TOGGLE: &str = "toggle";
const MENU_RESET_POSITION: &str = "reset-position";
const MENU_QUIT: &str = "quit";

pub fn create_tray(app: &AppHandle) -> tauri::Result<()> {
    let toggle = MenuItem::with_id(app, MENU_TOGGLE, "Mostrar / ocultar isla", true, None::<&str>)?;
    let reset_item =
        MenuItem::with_id(app, MENU_RESET_POSITION, "Volver arriba al centro", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, MENU_QUIT, "Salir", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&toggle, &reset_item, &separator, &quit])?;

    let mut builder = TrayIconBuilder::with_id("main")
        .tooltip("Pulse Monitor")
        .menu(&menu)
        // El menú solo aparece con clic derecho; el izquierdo lo usamos para mostrar/ocultar
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            MENU_TOGGLE => toggle_island(app),
            MENU_RESET_POSITION => reset_position(app),
            MENU_QUIT => app.exit(0),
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

/// Devuelve la isla a su lugar original (arriba al centro del monitor principal).
/// Útil si la moviste y la perdiste de vista.
fn reset_position(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else { return };

    if let Err(e) = crate::island::place_top_center(&window).and_then(|_| window.show()) {
        eprintln!("no se pudo mover la isla: {e}");
    }
}

/// Si la isla está visible la oculta, y si está oculta la muestra.
fn toggle_island(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else { return };

    let result = if window.is_visible().unwrap_or(false) {
        window.hide()
    } else {
        window.show()
    };

    if let Err(e) = result {
        eprintln!("no se pudo mostrar/ocultar la isla: {e}");
    }
}
