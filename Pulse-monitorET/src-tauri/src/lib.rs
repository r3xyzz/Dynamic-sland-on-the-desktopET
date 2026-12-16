mod commands;
mod models;
mod monitor;
mod sensors;

use std::sync::{Arc, Mutex};

use commands::{AppState, TemperatureState};
use monitor::Monitor;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Lista de temperaturas compartida: el hilo de sensores escribe, los comandos leen
    let temperatures = Arc::new(Mutex::new(Vec::new()));
    sensors::spawn_sensor_thread(temperatures.clone());

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        // Creamos el Monitor UNA vez y Tauri lo comparte con todos los comandos
        .manage(AppState(Mutex::new(Monitor::new())))
        .manage(TemperatureState(temperatures))
        // Registramos los comandos que React puede llamar
        .invoke_handler(tauri::generate_handler![
            commands::get_system_info,
            commands::get_snapshot,
            commands::get_top_processes,
            commands::get_temperatures,
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar Pulse Monitor");
}
