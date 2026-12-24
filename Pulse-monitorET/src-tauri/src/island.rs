//! Comportamiento de "isla dinámica" de la ventana.
//!
//! La ventana es grande y transparente, pero solo la isla (la píldora negra)
//! debe recibir el mouse. Fuera de ella, los clics tienen que pasar a las
//! ventanas de abajo ("click-through"). Para eso un hilo revisa cada 50 ms
//! dónde está el cursor y activa o desactiva el click-through.
//!
//! El mismo hilo se encarga del "Modo isla" (siempre encima o pegada al escritorio, ver
//! desktop.rs) y de saber si la isla se ve: si no, los demás hilos y React descansan.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde::Deserialize;
use tauri::{Emitter, Monitor, PhysicalPosition, WebviewWindow};

use crate::desktop;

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

/// Cada cuántas vueltas del hilo se revisa si la isla se ve y sigue en su lugar (200 ms).
const SCREEN_CHECK_TICKS: u32 = 4;

/// Evento que le avisa a React que la isla se dejó de ver o se volvió a ver.
const ON_SCREEN_EVENT: &str = "on-screen";

/// true en el modo isla "Escritorio", false en "Superpuesta".
static ON_DESKTOP: AtomicBool = AtomicBool::new(false);
/// false si la isla está oculta o, en modo "Escritorio", tapada por otras ventanas.
static ON_SCREEN: AtomicBool = AtomicBool::new(true);

/// ¿Se ve la isla? Los hilos que leen datos descansan mientras sea false.
pub fn is_on_screen() -> bool {
    ON_SCREEN.load(Ordering::SeqCst)
}

pub fn is_on_desktop() -> bool {
    ON_DESKTOP.load(Ordering::SeqCst)
}

/// Cambia el modo isla: pegada al escritorio (`true`) o siempre encima de todo (`false`).
pub fn set_on_desktop(window: &WebviewWindow, on_desktop: bool) -> tauri::Result<()> {
    ON_DESKTOP.store(on_desktop, Ordering::SeqCst);
    window.set_always_on_top(!on_desktop)
}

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
        let mut tick = 0;

        loop {
            thread::sleep(POLL);

            tick = (tick + 1) % SCREEN_CHECK_TICKS;
            if tick == 0 {
                check_screen(&window, &zone);
            }
            if !is_on_screen() {
                continue; // nadie la ve: no hace falta seguir el mouse
            }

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

/// Mantiene la isla en su lugar (modo "Escritorio") y avisa si se dejó de ver o se volvió a ver.
fn check_screen(window: &WebviewWindow, zone: &SharedZone) {
    let on_screen = if crate::tray_stats::is_island_hidden() {
        false
    } else if is_on_desktop() {
        // Si algo falla, mejor suponer que se ve
        visible_on_desktop(window, zone).unwrap_or(true)
    } else {
        true
    };

    if ON_SCREEN.swap(on_screen, Ordering::SeqCst) != on_screen
        && let Err(e) = window.emit(ON_SCREEN_EVENT, on_screen)
    {
        eprintln!("no se pudo avisar si la isla se ve: {e}");
    }
}

fn visible_on_desktop(window: &WebviewWindow, zone: &SharedZone) -> tauri::Result<bool> {
    desktop::stay_on_desktop(window)?;

    let area = zone_on_screen(window, zone)?;
    let y = ((area.top + area.bottom) / 2.0) as i32;
    // Con que se vea un pedazo (izquierda, centro o derecha) alcanza
    let points = [0.05, 0.5, 0.95].map(|part| ((area.left + (area.right - area.left) * part) as i32, y));
    desktop::is_uncovered(window, &points)
}

/// ¿Está el cursor dentro de la zona de la isla?
fn cursor_inside_zone(window: &WebviewWindow, zone: &SharedZone) -> tauri::Result<bool> {
    let cursor = window.cursor_position()?;
    let area = zone_on_screen(window, zone)?;
    Ok(cursor.x >= area.left && cursor.x <= area.right && cursor.y >= area.top && cursor.y <= area.bottom)
}

/// Un rectángulo en píxeles físicos (reales de la pantalla).
struct ScreenArea {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

/// Dónde está la isla en la pantalla.
fn zone_on_screen(window: &WebviewWindow, zone: &SharedZone) -> tauri::Result<ScreenArea> {
    let zone = zone.lock().map(|guard| *guard).unwrap_or_default();
    let origin = window.inner_position()?;
    let scale = window.scale_factor()?; // ej: 1.25 si Windows está al 125%

    let left = origin.x as f64 + zone.x * scale;
    let top = origin.y as f64 + zone.y * scale;
    Ok(ScreenArea {
        left,
        top,
        right: left + zone.width * scale,
        bottom: top + zone.height * scale,
    })
}
