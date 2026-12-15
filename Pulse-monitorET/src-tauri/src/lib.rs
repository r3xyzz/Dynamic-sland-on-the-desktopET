mod commands;
mod models;
mod monitor;

use std::sync::Mutex;

use commands::AppState;
use monitor::Monitor;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        // Creamos el Monitor UNA vez y Tauri lo comparte con todos los comandos
        .manage(AppState(Mutex::new(Monitor::new())))
        // Registramos los comandos que React puede llamar
        .invoke_handler(tauri::generate_handler![
            commands::get_system_info,
            commands::get_snapshot,
            commands::get_top_processes,
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar Pulse Monitor");
}