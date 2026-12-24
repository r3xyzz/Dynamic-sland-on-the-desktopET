//! Con la isla oculta, CPU, RAM y GPU pasan a la bandeja del sistema (junto al reloj).
//!
//! Cada uno es un ícono propio con el porcentaje dibujado adentro y una barrita
//! abajo, del color de la isla (azul CPU, morado RAM, verde GPU). Al volver a
//! mostrar la isla, los íconos desaparecen.
//!
//! Los dibujamos a mano, píxel por píxel, con una fuente de números de 5×7:
//! así no hace falta ninguna librería de imágenes ni de fuentes.

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use sysinfo::System;
use tauri::AppHandle;
use tauri::image::Image;
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

use crate::gpu::SharedGpus;

/// true mientras la isla está oculta (lo cambia tray.rs).
static ISLAND_HIDDEN: AtomicBool = AtomicBool::new(false);

/// Cada cuánto se actualizan los íconos.
const REFRESH: Duration = Duration::from_secs(1);

/// Los íconos se dibujan a 32×32; Windows los achica al tamaño de la bandeja.
const SIZE: u32 = 32;

/// Un ícono de la bandeja por dato.
struct Stat {
    /// ID del ícono en Tauri
    id: &'static str,
    label: &'static str,
    /// Color de fondo (el mismo de la isla)
    color: [u8; 3],
}

const CPU: Stat = Stat {
    id: "stat-cpu",
    label: "CPU",
    color: [0x4f, 0x8c, 0xff],
};
const RAM: Stat = Stat {
    id: "stat-ram",
    label: "RAM",
    color: [0xa4, 0x6b, 0xff],
};
const GPU: Stat = Stat {
    id: "stat-gpu",
    label: "GPU",
    color: [0x76, 0xb9, 0x00],
};

/// La isla se ocultó o se volvió a mostrar.
pub fn set_island_hidden(hidden: bool) {
    ISLAND_HIDDEN.store(hidden, Ordering::SeqCst);
}

pub fn is_island_hidden() -> bool {
    ISLAND_HIDDEN.load(Ordering::SeqCst)
}

/// Lanza el hilo que crea, actualiza y quita los íconos según la isla esté oculta o no.
pub fn spawn_tray_stats_thread(app: AppHandle, gpus: SharedGpus) {
    thread::spawn(move || {
        // Un lector de sysinfo propio, para no esperar al de la isla
        let mut sys = System::new();
        let mut showing = false;

        loop {
            let hidden = is_island_hidden();

            if hidden {
                sys.refresh_cpu_usage();
                sys.refresh_memory();
                let cpu = sys.global_cpu_usage();
                let ram = sys.used_memory() as f32 / sys.total_memory().max(1) as f32 * 100.0;
                let gpu = gpus
                    .lock()
                    .ok()
                    .and_then(|g| g.first().map(|g| g.usage as f32));

                update(&app, &CPU, Some(cpu));
                update(&app, &RAM, Some(ram));
                update(&app, &GPU, gpu); // sin GPU NVIDIA no se muestra
                showing = true;
            } else if showing {
                for stat in [&CPU, &RAM, &GPU] {
                    remove(&app, stat.id);
                }
                showing = false;
            }

            thread::sleep(REFRESH);
        }
    });
}

/// Crea el ícono si no existe, o le cambia el número si ya estaba.
fn update(app: &AppHandle, stat: &'static Stat, percent: Option<f32>) {
    let Some(percent) = percent else {
        remove(app, stat.id);
        return;
    };
    let percent = percent.clamp(0.0, 100.0);
    let tooltip = format!("{} {:.0}% · Pulse Monitor", stat.label, percent);
    let rgba = draw_icon(percent.round() as u32, stat.color);

    // Los íconos de la bandeja se tocan desde el hilo principal de la app
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let icon = Image::new_owned(rgba, SIZE, SIZE);

        if let Some(tray) = handle.tray_by_id(stat.id) {
            let _ = tray.set_icon(Some(icon));
            let _ = tray.set_tooltip(Some(&tooltip));
            return;
        }

        let result = TrayIconBuilder::with_id(stat.id)
            .icon(icon)
            .tooltip(&tooltip)
            // Clic en cualquiera de los números: volver a mostrar la isla
            .on_tray_icon_event(|tray, event| {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
                {
                    crate::tray::show_island(tray.app_handle());
                }
            })
            .build(&handle);
        if let Err(e) = result {
            eprintln!("no se pudo crear el ícono de {}: {e}", stat.label);
        }
    });
}

fn remove(app: &AppHandle, id: &'static str) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let _ = handle.remove_tray_by_id(id);
    });
}

/// Números del 0 al 9 en una cuadrícula de 5×7 (cada fila: 5 bits, el de la izquierda primero).
const DIGITS: [[u8; 7]; 10] = [
    [
        0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
    ], // 0
    [
        0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
    ], // 1
    [
        0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
    ], // 2
    [
        0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
    ], // 3
    [
        0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
    ], // 4
    [
        0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
    ], // 5
    [
        0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
    ], // 6
    [
        0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
    ], // 7
    [
        0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
    ], // 8
    [
        0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
    ], // 9
];

/// Dibuja el ícono: cuadrado redondeado del color del dato, el número en blanco
/// y una barra abajo que se llena según el porcentaje. Devuelve los píxeles RGBA.
fn draw_icon(percent: u32, color: [u8; 3]) -> Vec<u8> {
    let mut pixels = vec![0u8; (SIZE * SIZE * 4) as usize];
    let mut put = |x: u32, y: u32, rgb: [u8; 3], alpha: u8| {
        let i = ((y * SIZE + x) * 4) as usize;
        pixels[i..i + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], alpha]);
    };

    // Fondo: cuadrado con las esquinas redondeadas (radio 6)
    let radius = 6i32;
    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = (radius - x as i32)
                .max(x as i32 - (SIZE as i32 - 1 - radius))
                .max(0);
            let dy = (radius - y as i32)
                .max(y as i32 - (SIZE as i32 - 1 - radius))
                .max(0);
            if dx * dx + dy * dy <= radius * radius {
                put(x, y, color, 255);
            }
        }
    }

    // Número: dos cifras (99 como máximo para que entre), cada píxel de la fuente = 2×2
    let value = percent.min(99);
    let text: Vec<usize> = if value >= 10 {
        vec![(value / 10) as usize, (value % 10) as usize]
    } else {
        vec![value as usize]
    };
    let scale = 2;
    let gap = 2;
    let width = text.len() as u32 * 5 * scale + (text.len() as u32 - 1) * gap;
    let start_x = (SIZE - width) / 2;
    let start_y = 4;
    for (n, digit) in text.iter().enumerate() {
        let left = start_x + n as u32 * (5 * scale + gap);
        for (row, bits) in DIGITS[*digit].iter().enumerate() {
            for col in 0..5 {
                if bits & (1 << (4 - col)) != 0 {
                    for sy in 0..scale {
                        for sx in 0..scale {
                            put(
                                left + col * scale + sx,
                                start_y + row as u32 * scale + sy,
                                [255; 3],
                                255,
                            );
                        }
                    }
                }
            }
        }
    }

    // Barra: fondo oscuro y relleno blanco según el porcentaje
    let (bar_left, bar_right, bar_top, bar_bottom) = (5, SIZE - 5, 22, 27);
    let filled =
        bar_left + ((bar_right - bar_left) as f32 * percent.min(100) as f32 / 100.0).round() as u32;
    for y in bar_top..bar_bottom {
        for x in bar_left..bar_right {
            if x < filled {
                put(x, y, [255; 3], 255);
            } else {
                put(x, y, [0; 3], 90);
            }
        }
    }

    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dibuja "42" en texto para ver que la fuente se arma bien: `cargo test tray_stats -- --nocapture`
    #[test]
    fn draw_icon_ascii() {
        let pixels = draw_icon(42, CPU.color);
        assert_eq!(pixels.len(), (SIZE * SIZE * 4) as usize);
        for y in 0..SIZE {
            let line: String = (0..SIZE)
                .map(|x| {
                    let i = ((y * SIZE + x) * 4) as usize;
                    match (pixels[i], pixels[i + 3]) {
                        (_, 0) => ' ',
                        (255, 255) if pixels[i + 1] == 255 => '#',
                        _ => '.',
                    }
                })
                .collect();
            println!("{line}");
        }
    }
}
