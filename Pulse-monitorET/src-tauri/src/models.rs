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
    /// Temperatura en °C, si el disco la informa
    pub temperature: Option<i16>,
    /// Temperatura a la que el disco empieza a frenarse, si la informa
    pub temperature_limit: Option<i16>,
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

/// Datos de una tarjeta de video NVIDIA.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GpuInfo {
    /// Ej: "NVIDIA GeForce RTX 3060"
    pub name: String,
    /// Porcentaje de uso (0-100)
    pub usage: u32,
    /// Temperatura en °C
    pub temperature: u32,
    /// Temperatura a la que la GPU empieza a bajar su velocidad para protegerse
    pub temperature_limit: Option<u32>,
    /// Memoria de video (VRAM) en bytes
    pub memory_used: u64,
    pub memory_total: u64,
}

/// Lo que suena ahora (Spotify, YouTube en el navegador, etc.). Ver media.rs.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaInfo {
    /// App que reproduce, ej: "Spotify", "Brave"
    pub app: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub is_playing: bool,
    /// Posición y duración en milisegundos, si la app las informa
    pub position_ms: Option<u64>,
    pub duration_ms: Option<u64>,
    /// Qué botones acepta la app
    pub can_play_pause: bool,
    pub can_next: bool,
    pub can_previous: bool,
    /// Cambia cuando cambia la carátula (0 = sin carátula): React la pide con get_media_cover
    pub cover_id: u32,
}
