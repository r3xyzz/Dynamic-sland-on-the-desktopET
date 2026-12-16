//! Ícono en la bandeja del sistema (los íconos ocultos junto al reloj de Windows).
//!
//! - Clic izquierdo: muestra u oculta la isla.
//! - Clic derecho: menú con "Mostrar / ocultar isla" y "Salir".

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

/// IDs para saber qué opción del menú se eligió.
const MENU_TOGGLE: &str = "toggle";
const MENU_QUIT: &str = "quit";

pub fn create_tray(app: &AppHandle) -> tauri::Result<()> {
    let toggle = MenuItem::with_id(app, MENU_TOGGLE, "Mostrar / ocultar isla", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, MENU_QUIT, "Salir", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&toggle, &separator, &quit])?;

    let mut builder = TrayIconBuilder::with_id("main")
        .tooltip("Pulse Monitor")
        .menu(&menu)
        // El menú solo aparece con clic derecho; el izquierdo lo usamos para mostrar/ocultar
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            MENU_TOGGLE => toggle_island(app),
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
