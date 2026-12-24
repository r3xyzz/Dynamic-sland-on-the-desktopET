use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use nvml_wrapper::enum_wrappers::device::{TemperatureSensor, TemperatureThreshold};
use nvml_wrapper::{Device, Nvml};

use crate::models::GpuInfo;

/// Lista de GPUs compartida entre el hilo que las lee y los comandos.
pub type SharedGpus = Arc<Mutex<Vec<GpuInfo>>>;

/// Cada cuánto se lee la GPU.
const REFRESH: Duration = Duration::from_secs(1);

/// Lanza un hilo en segundo plano que actualiza `shared` cada segundo.
pub fn spawn_gpu_thread(shared: SharedGpus) {
    thread::spawn(move || {
        // NVML viene con el driver de NVIDIA. Si no existe (PC sin GPU NVIDIA),
        // el hilo termina y la lista queda vacía.
        let Ok(nvml) = Nvml::init() else { return };

        loop {
            // Con la isla tapada nadie usa estos datos. Oculta sí: van a los íconos de la bandeja.
            if !crate::island::is_on_screen() && !crate::tray_stats::is_island_hidden() {
                thread::sleep(REFRESH);
                continue;
            }

            let count = nvml.device_count().unwrap_or(0);
            let gpus: Vec<GpuInfo> = (0..count)
                .filter_map(|index| nvml.device_by_index(index).ok())
                .filter_map(|device| read_gpu(&device))
                .collect();

            if let Ok(mut guard) = shared.lock() {
                *guard = gpus;
            }

            thread::sleep(REFRESH);
        }
    });
}

/// Lee una GPU. Devuelve `None` si no se pudo leer lo esencial.
fn read_gpu(device: &Device<'_>) -> Option<GpuInfo> {
    let memory = device.memory_info().ok()?;

    Some(GpuInfo {
        name: device.name().unwrap_or_else(|_| "GPU".into()),
        usage: device.utilization_rates().map(|u| u.gpu).unwrap_or(0),
        temperature: device.temperature(TemperatureSensor::Gpu).ok()?,
        temperature_limit: device
            .temperature_threshold(TemperatureThreshold::Slowdown)
            .ok(),
        memory_used: memory.used,
        memory_total: memory.total,
    })
}
