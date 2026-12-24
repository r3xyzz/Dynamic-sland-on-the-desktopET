use std::time::{Duration, Instant};
use sysinfo::{Disks, Networks, ProcessesToUpdate, System};

use crate::disk_temp::SharedDiskTemps;
use crate::models::{DiskInfo, ProcessInfo, Snapshot, SystemInfo};

/// El espacio en disco cambia lento: con leerlo cada 10 segundos alcanza.
const DISK_REFRESH: Duration = Duration::from_secs(10);

/// Guarda los lectores de sysinfo para reutilizarlos entre llamadas.
pub struct Monitor {
    sys: System,
    networks: Networks,
    disks: Disks,
    /// Temperaturas que actualiza el hilo de disk_temp.rs
    disk_temps: SharedDiskTemps,
    last_net_refresh: Instant,
    last_disk_refresh: Instant,
}

impl Monitor {
    pub fn new(disk_temps: SharedDiskTemps) -> Self {
        Self {
            sys: System::new_all(),
            networks: Networks::new_with_refreshed_list(),
            disks: Disks::new_with_refreshed_list(),
            disk_temps,
            last_net_refresh: Instant::now(),
            last_disk_refresh: Instant::now(),
        }
    }

    pub fn system_info(&self) -> SystemInfo {
        SystemInfo {
            os_name: System::name().unwrap_or_default(),
            os_version: System::os_version().unwrap_or_default(),
            host_name: System::host_name().unwrap_or_default(),
            cpu_brand: self
                .sys
                .cpus()
                .first()
                .map(|cpu| cpu.brand().trim().to_string())
                .unwrap_or_default(),
            cpu_threads: self.sys.cpus().len(),
            total_memory: self.sys.total_memory(),
            uptime_secs: System::uptime(),
        }
    }

    pub fn snapshot(&mut self) -> Snapshot {
        // 1. Actualizar los datos
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        self.networks.refresh(true);
        if self.last_disk_refresh.elapsed() >= DISK_REFRESH {
            self.disks.refresh(true);
            self.last_disk_refresh = Instant::now();
        }

        // 2. Red: sysinfo da bytes desde el último refresh -> lo pasamos a bytes/segundo
        let elapsed = self.last_net_refresh.elapsed().as_secs_f64().max(0.001);
        self.last_net_refresh = Instant::now();

        let (rx, tx) = self
            .networks
            .iter()
            .fold((0u64, 0u64), |(rx, tx), (_name, data)| {
                (rx + data.received(), tx + data.transmitted())
            });

        // 3. Temperaturas de los discos (las lee otro hilo; aquí solo las copiamos)
        let disk_temps = self.disk_temps.lock().map(|t| t.clone()).unwrap_or_default();

        // 4. Armar la respuesta
        Snapshot {
            cpu_usage: self.sys.global_cpu_usage(),
            cpu_per_core: self.sys.cpus().iter().map(|cpu| cpu.cpu_usage()).collect(),
            memory_used: self.sys.used_memory(),
            memory_total: self.sys.total_memory(),
            swap_used: self.sys.used_swap(),
            swap_total: self.sys.total_swap(),
            net_rx_per_sec: (rx as f64 / elapsed) as u64,
            net_tx_per_sec: (tx as f64 / elapsed) as u64,
            disks: self
                .disks
                .list()
                .iter()
                .map(|disk| {
                    let mount_point = disk.mount_point().to_string_lossy().into_owned();
                    let temp = disk_temps.get(&mount_point);
                    DiskInfo {
                        name: disk.name().to_string_lossy().into_owned(),
                        total_space: disk.total_space(),
                        available_space: disk.available_space(),
                        temperature: temp.map(|t| t.celsius),
                        temperature_limit: temp.and_then(|t| t.limit),
                        mount_point,
                    }
                })
                .collect(),
        }
    }

    pub fn top_processes(&mut self, limit: usize) -> Vec<ProcessInfo> {
        self.sys.refresh_processes(ProcessesToUpdate::All, true);

        // sysinfo da el % de UN núcleo (puede pasar de 100%), así que dividimos por los núcleos
        let cores = self.sys.cpus().len().max(1) as f32;

        let mut list: Vec<ProcessInfo> = self
            .sys
            .processes()
            .values()
            .map(|p| ProcessInfo {
                pid: p.pid().as_u32(),
                name: p.name().to_string_lossy().into_owned(),
                cpu_usage: p.cpu_usage() / cores,
                memory: p.memory(),
            })
            .collect();

        // Ordenar de mayor a menor uso de CPU y quedarnos con los primeros `limit`
        list.sort_by(|a, b| b.cpu_usage.total_cmp(&a.cpu_usage));
        list.truncate(limit);
        list
    }
}