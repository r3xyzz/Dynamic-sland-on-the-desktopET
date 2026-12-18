//! Comportamiento de "isla dinámica" de la ventana.
//!
//! La ventana es grande y transparente, pero solo la isla (la píldora negra)
//! debe recibir el mouse. Fuera de ella, los clics tienen que pasar a las
//! ventanas de abajo ("click-through"). Para eso un hilo revisa cada 50 ms
//! dónde está el cursor y activa o desactiva el click-through.

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde::Deserialize;
use tauri::{Monitor, PhysicalPosition, WebviewWindow};

/// Zona de la ventana que ocupa la isla, en píxeles CSS (lógicos)
/// y relativa a la esquina superior izquierda de la ventana.
/// React la actualiza cada vez que la isla se abre o se cierra.
#[derive(Clone, Copy, Default, Deserialize)]
pub struct HoverZone {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

pub type SharedZone = Arc<Mutex<HoverZone>>;

/// Cada cuánto se revisa la posición del mouse.
const POLL: Duration = Duration::from_millis(50);

/// Centra la ventana arriba en el monitor principal (al abrir la app).
pub fn place_top_center(window: &WebviewWindow) -> tauri::Result<()> {
    place_top_center_on(window, window.primary_monitor()?)
}

/// Centra la ventana arriba en el monitor donde está ahora la isla
/// ("Volver arriba al centro"). Si no se sabe cuál es, usa el principal.
pub fn place_top_center_current_monitor(window: &WebviewWindow) -> tauri::Result<()> {
    let monitor = match window.current_monitor()? {
        Some(monitor) => Some(monitor),
        None => window.primary_monitor()?,
    };
    place_top_center_on(window, monitor)
}

fn place_top_center_on(window: &WebviewWindow, monitor: Option<Monitor>) -> tauri::Result<()> {
    let Some(monitor) = monitor else {
        return Ok(());
    };

    let window_width = window.outer_size()?.width as i32;
    let monitor_pos = monitor.position();
    let x = monitor_pos.x + (monitor.size().width as i32 - window_width) / 2;

    window.set_position(PhysicalPosition::new(x, monitor_pos.y))
}

/// Lanza el hilo que activa el click-through cuando el mouse está fuera de la isla.
pub fn spawn_click_through_thread(window: WebviewWindow, zone: SharedZone) {
    thread::spawn(move || {
        // Último valor aplicado, para no llamar a Windows si no cambió nada
        let mut ignoring: Option<bool> = None;

        loop {
            thread::sleep(POLL);

            let inside = cursor_inside_zone(&window, &zone).unwrap_or(false);
            let should_ignore = !inside;

            if ignoring != Some(should_ignore)
                && window.set_ignore_cursor_events(should_ignore).is_ok()
            {
                ignoring = Some(should_ignore);
            }
        }
    });
}

/// ¿Está el cursor dentro de la zona de la isla?
fn cursor_inside_zone(window: &WebviewWindow, zone: &SharedZone) -> tauri::Result<bool> {
    let zone = match zone.lock() {
        Ok(guard) => *guard,
        Err(_) => return Ok(false),
    };

    // Todo en píxeles físicos (reales de la pantalla)
    let cursor = window.cursor_position()?;
    let origin = window.inner_position()?;
    let scale = window.scale_factor()?; // ej: 1.25 si Windows está al 125%

    let left = origin.x as f64 + zone.x * scale;
    let top = origin.y as f64 + zone.y * scale;
    let right = left + zone.width * scale;
    let bottom = top + zone.height * scale;

    Ok(cursor.x >= left && cursor.x <= right && cursor.y >= top && cursor.y <= bottom)
}
