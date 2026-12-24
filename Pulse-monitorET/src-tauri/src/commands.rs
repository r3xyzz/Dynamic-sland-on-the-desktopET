use std::sync::Mutex;
use tauri::{AppHandle, State, WebviewWindow};

use crate::gpu::SharedGpus;
use crate::island::{HoverZone, SharedZone};
use crate::media::{MediaCommand, MediaState};
use crate::models::{GpuInfo, MediaInfo, ProcessInfo, Snapshot, SystemInfo};
use crate::monitor::Monitor;
use crate::tray::{
    BackgroundMenu, LayerMenu, ModeMenu, SectionsMenu, BACKGROUND_COVER, BACKGROUND_SOLID, BACKGROUND_TRANSLUCENT,
    LAYER_DESKTOP, LAYER_OVERLAY, MODE_MUSIC, MODE_SPECS,
};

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

/// Estado con las GPUs que actualiza el hilo de `gpu.rs`.
pub struct GpuState(pub SharedGpus);

#[tauri::command]
pub async fn get_gpus(state: State<'_, GpuState>) -> Result<Vec<GpuInfo>, String> {
    let gpus = state.0.lock().map_err(|e| e.to_string())?;
    Ok(gpus.clone())
}

/// Estado con la zona de la isla que recibe el mouse (ver `island.rs`).
pub struct IslandState(pub SharedZone);

/// React avisa dónde está la isla cada vez que se abre o se cierra.
#[tauri::command]
pub async fn set_hover_zone(state: State<'_, IslandState>, zone: HoverZone) -> Result<(), String> {
    let mut current = state.0.lock().map_err(|e| e.to_string())?;
    *current = zone;
    Ok(())
}

/// Empieza a mover la ventana con el mouse (como arrastrar una barra de título).
/// Windows se encarga del resto: seguir el mouse, cambiar de monitor, etc.
#[tauri::command]
pub async fn start_drag(window: WebviewWindow) -> Result<(), String> {
    window.start_dragging().map_err(|e| e.to_string())
}

/// Cierra la aplicación (la ventana no tiene barra de título ni botón cerrar).
#[tauri::command]
pub fn exit_app(app: AppHandle) {
    app.exit(0);
}

/// React avisa al arrancar qué fondo había guardado, para marcarlo en el menú de la bandeja.
#[tauri::command]
pub fn set_background(menu: State<'_, BackgroundMenu>, mode: String) -> Result<(), String> {
    if ![BACKGROUND_SOLID, BACKGROUND_TRANSLUCENT, BACKGROUND_COVER].contains(&mode.as_str()) {
        return Err(format!("fondo desconocido: {mode}"));
    }
    menu.select(&mode).map_err(|e| e.to_string())
}

/// React avisa al arrancar qué modo de la isla cerrada había guardado, para marcarlo en el menú.
#[tauri::command]
pub fn set_mode(menu: State<'_, ModeMenu>, mode: String) -> Result<(), String> {
    if ![MODE_SPECS, MODE_MUSIC].contains(&mode.as_str()) {
        return Err(format!("modo desconocido: {mode}"));
    }
    menu.select(&mode).map_err(|e| e.to_string())
}

/// React avisa al arrancar qué "Modo isla" había guardado: lo marcamos en el menú y lo aplicamos.
#[tauri::command]
pub fn set_layer(window: WebviewWindow, menu: State<'_, LayerMenu>, mode: String) -> Result<(), String> {
    if ![LAYER_OVERLAY, LAYER_DESKTOP].contains(&mode.as_str()) {
        return Err(format!("modo isla desconocido: {mode}"));
    }
    menu.select(&mode).map_err(|e| e.to_string())?;
    crate::island::set_on_desktop(&window, mode == LAYER_DESKTOP).map_err(|e| e.to_string())
}

/// ¿Se ve la isla, o está oculta o tapada? (ver island.rs)
#[tauri::command]
pub fn is_on_screen() -> bool {
    crate::island::is_on_screen()
}

/// React enciende el espectro mientras lo muestra (ver spectrum.rs).
#[tauri::command]
pub fn set_spectrum(enabled: bool) {
    crate::spectrum::set_enabled(enabled);
}

/// Lo que suena ahora, o `null` si no suena nada.
#[tauri::command]
pub async fn get_media(state: State<'_, MediaState>) -> Result<Option<MediaInfo>, String> {
    let data = state.data.lock().map_err(|e| e.to_string())?;
    Ok(data.now_playing.as_ref().map(|np| np.to_info()))
}

/// La carátula como `data:image/...;base64,...`. Va aparte porque pesa:
/// React la pide solo cuando cambia `coverId`.
#[tauri::command]
pub async fn get_media_cover(state: State<'_, MediaState>) -> Result<Option<String>, String> {
    let data = state.data.lock().map_err(|e| e.to_string())?;
    Ok(data.cover.clone())
}

/// Botones del reproductor: "play-pause", "next" o "previous".
#[tauri::command]
pub async fn media_control(state: State<'_, MediaState>, action: String) -> Result<(), String> {
    let command = match action.as_str() {
        "play-pause" => MediaCommand::PlayPause,
        "next" => MediaCommand::Next,
        "previous" => MediaCommand::Previous,
        other => return Err(format!("acción desconocida: {other}")),
    };
    let sender = state.commands.lock().map_err(|e| e.to_string())?;
    sender.send(command).map_err(|e| e.to_string())
}

/// React avisa al arrancar qué secciones de la isla abierta había ocultado el usuario,
/// para desmarcarlas en el menú de la bandeja.
#[tauri::command]
pub fn set_hidden_sections(menu: State<'_, SectionsMenu>, hidden: Vec<String>) -> Result<(), String> {
    menu.sync(&hidden).map_err(|e| e.to_string())
}
