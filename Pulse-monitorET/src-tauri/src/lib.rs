mod commands;
mod gpu;
mod island;
mod models;
mod monitor;
mod tray;
mod updater;

use std::sync::{Arc, Mutex};

use tauri::Manager;

use commands::{AppState, GpuState, IslandState};
use island::HoverZone;
use monitor::Monitor;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Datos de la GPU: el hilo de gpu.rs escribe, el comando get_gpus lee
    let gpus = Arc::new(Mutex::new(Vec::new()));
    gpu::spawn_gpu_thread(gpus.clone());

    // Zona de la isla: React la escribe, el hilo de island.rs la lee
    let hover_zone = Arc::new(Mutex::new(HoverZone::default()));

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        // Actualizaciones desde GitHub (ver updater.rs) y ventanitas de mensaje
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        // Creamos el Monitor UNA vez y Tauri lo comparte con todos los comandos
        .manage(AppState(Mutex::new(Monitor::new())))
        .manage(GpuState(gpus))
        .manage(IslandState(hover_zone.clone()))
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
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar Pulse Monitor");
}
