use std::sync::Mutex;
use tauri::State;

use crate::models::{ProcessInfo, Snapshot, SystemInfo, TemperatureReading};
use crate::monitor::Monitor;
use crate::sensors::SharedTemperatures;

/// Estado global de la app: un Monitor protegido por un Mutex.
pub struct AppState(pub Mutex<Monitor>);

#[tauri::command]
pub async fn get_system_info(state: State<'_, AppState>) -> Result<SystemInfo, String> {
    let monitor = state.0.lock().map_err(|e| e.to_string())?;
    Ok(monitor.system_info())
}

#[tauri::command]
pub async fn get_snapshot(state: State<'_, AppState>) -> Result<Snapshot, String> {
    let mut monitor = state.0.lock().map_err(|e| e.to_string())?;
    Ok(monitor.snapshot())
}

#[tauri::command]
pub async fn get_top_processes(
    state: State<'_, AppState>,
    limit: Option<usize>,
) -> Result<Vec<ProcessInfo>, String> {
    let mut monitor = state.0.lock().map_err(|e| e.to_string())?;
    Ok(monitor.top_processes(limit.unwrap_or(10)))
}
/// Estado con las temperaturas que actualiza el hilo de sensores.
pub struct TemperatureState(pub SharedTemperatures);

#[tauri::command]
pub async fn get_temperatures(
    state: State<'_, TemperatureState>,
) -> Result<Vec<TemperatureReading>, String> {
    let temps = state.0.lock().map_err(|e| e.to_string())?;
    Ok(temps.clone())
}
