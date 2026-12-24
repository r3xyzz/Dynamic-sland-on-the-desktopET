mod commands;
mod desktop;
mod disk_temp;
mod gpu;
mod island;
mod media;
mod models;
mod monitor;
mod spectrum;
mod tray;
mod tray_stats;
mod updater;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use tauri::Manager;

use commands::{AppState, GpuState, IslandState};
use island::HoverZone;
use monitor::Monitor;

/// Nombre del valor en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
/// Si lo cambias, cámbialo también en installer-hooks.nsh.
const AUTOSTART_NAME: &str = "Pulse Monitor";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Datos de la GPU: el hilo de gpu.rs escribe, el comando get_gpus lee
    let gpus = Arc::new(Mutex::new(Vec::new()));
    gpu::spawn_gpu_thread(gpus.clone());
    let tray_gpus = gpus.clone();

    // Temperatura de los discos: el hilo de disk_temp.rs escribe, el Monitor lee
    let disk_temps = Arc::new(Mutex::new(HashMap::new()));
    disk_temp::spawn_disk_temp_thread(disk_temps.clone());

    // Zona de la isla: React la escribe, el hilo de island.rs la lee
    let hover_zone = Arc::new(Mutex::new(HoverZone::default()));

    tauri::Builder::default()
        // Una sola isla: si la app ya está abierta y se vuelve a abrir, este segundo
        // proceso se cierra solo y en su lugar se muestra la isla que ya estaba.
        // Tiene que ser el primer plugin para cortar antes de crear nada más.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_island(app);
        }))
        .plugin(tauri_plugin_opener::init())
        // "Iniciar con Windows" del menú de la bandeja (ver tray.rs). Usa la clave
        // Run del registro del usuario, con este nombre (el desinstalador la borra).
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .app_name(AUTOSTART_NAME)
                .build(),
        )
        // Actualizaciones desde GitHub (ver updater.rs) y ventanitas de mensaje
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        // Creamos el Monitor UNA vez y Tauri lo comparte con todos los comandos
        .manage(AppState(Mutex::new(Monitor::new(disk_temps))))
        .manage(GpuState(gpus))
        .manage(IslandState(hover_zone.clone()))
        // Lo que suena ahora (Spotify, YouTube...): ver media.rs
        .manage(media::spawn_media_thread())
        // setup corre una vez, cuando la ventana ya existe
        .setup(move |app| {
            let window = app
                .get_webview_window("main")
                .expect("no existe la ventana 'main'");

            island::place_top_center(&window)?;
            window.show()?; // empieza oculta (tauri.conf.json) para no verla "saltar"
            island::spawn_click_through_thread(window, hover_zone);

            // Ícono en la bandeja del sistema con el menú de clic derecho
            tray::create_tray(app.handle())?;
            // Con la isla oculta, CPU/RAM/GPU se ven como íconos en la bandeja
            tray_stats::spawn_tray_stats_thread(app.handle().clone(), tray_gpus);
            // Espectro de la música para el modo "Música" de la isla cerrada
            spectrum::spawn_spectrum_thread(app.handle().clone());
            Ok(())
        })
        // Registramos los comandos que React puede llamar
        .invoke_handler(tauri::generate_handler![
            commands::get_system_info,
            commands::get_snapshot,
            commands::get_top_processes,
            commands::get_gpus,
            commands::set_hover_zone,
            commands::start_drag,
            commands::exit_app,
            commands::set_background,
            commands::set_mode,
            commands::set_layer,
            commands::is_on_screen,
            commands::set_spectrum,
            commands::set_hidden_sections,
            commands::get_media,
            commands::get_media_cover,
            commands::media_control,
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar Pulse Monitor");
}
