use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use nvml_wrapper::enum_wrappers::device::{TemperatureSensor, TemperatureThreshold};
use nvml_wrapper::Nvml;

use crate::models::TemperatureReading;

/// Lista de temperaturas compartida entre el hilo de sensores y los comandos.
pub type SharedTemperatures = Arc<Mutex<Vec<TemperatureReading>>>;

/// Cada cuánto se leen los sensores. Las temperaturas cambian lento,
/// así que no hace falta leerlas cada segundo.
const REFRESH: Duration = Duration::from_secs(2);

/// Lanza un hilo en segundo plano que actualiza `shared` cada 2 segundos.
pub fn spawn_sensor_thread(shared: SharedTemperatures) {
    thread::spawn(move || {
        // Se inicializa una sola vez. Si falla (ej: PC sin GPU NVIDIA),
        // el hilo termina y la lista queda vacía.
        let Ok(nvml) = Nvml::init() else { return };

        loop {
            let mut readings = Vec::new();
            read_nvidia_gpus(&nvml, &mut readings);

            if let Ok(mut guard) = shared.lock() {
                *guard = readings;
            }

            thread::sleep(REFRESH);
        }
    });
}

fn read_nvidia_gpus(nvml: &Nvml, out: &mut Vec<TemperatureReading>) {
    let count = nvml.device_count().unwrap_or(0);

    for index in 0..count {
        let Ok(device) = nvml.device_by_index(index) else { continue };
        let Ok(temp) = device.temperature(TemperatureSensor::Gpu) else { continue };

        out.push(TemperatureReading {
            label: device.name().unwrap_or_else(|_| format!("GPU {index}")),
            kind: "gpu".into(),
            celsius: temp as f32,
            critical: device
                .temperature_threshold(TemperatureThreshold::Slowdown)
                .ok()
                .map(|t| t as f32),
        });
    }
}
