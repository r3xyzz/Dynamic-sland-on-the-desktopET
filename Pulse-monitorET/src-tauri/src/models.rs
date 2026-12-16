use serde::Serialize;

/// Datos que casi no cambian: se piden una vez al abrir la app.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub os_name: String,
    pub os_version: String,
    pub host_name: String,
    pub cpu_brand: String,
    pub cpu_threads: usize,
    pub total_memory: u64,
    pub uptime_secs: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskInfo {
    pub name: String,
    pub mount_point: String,
    pub total_space: u64,
    pub available_space: u64,
}

/// "Foto" del sistema en un instante: se pide cada segundo.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub cpu_usage: f32,
    pub cpu_per_core: Vec<f32>,
    pub memory_used: u64,
    pub memory_total: u64,
    pub swap_used: u64,
    pub swap_total: u64,
    pub net_rx_per_sec: u64,
    pub net_tx_per_sec: u64,
    pub disks: Vec<DiskInfo>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_usage: f32,
    pub memory: u64,
}
/// Una lectura de temperatura de un componente.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TemperatureReading {
    /// Nombre a mostrar, ej: "NVIDIA GeForce RTX 3060"
    pub label: String,
    /// Tipo de sensor (por ahora solo "gpu")
    pub kind: String,
    pub celsius: f32,
    /// Temperatura a la que el componente empieza a protegerse (si se conoce)
    pub critical: Option<f32>,
}
