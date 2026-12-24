//! Temperatura de los discos (NVMe, SSD y discos duros SATA).
//!
//! Le pedimos a Windows la temperatura que reporta el propio disco
//! (`StorageDeviceTemperatureProperty`, la misma que muestra Configuración →
//! Discos y volúmenes). No hace falta ningún driver extra.
//!
//! Pasos para cada unidad (C:, D:, ...):
//! 1. Preguntar a qué disco físico pertenece (`\\.\C:` → disco 0).
//! 2. Pedirle la temperatura a ese disco (`\\.\PhysicalDrive0`).
//!
//! Corre en un hilo aparte, como la GPU, para que un disco lento nunca congele la isla.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use sysinfo::Disks;

/// Temperatura de un disco en °C.
#[derive(Clone, Copy)]
pub struct DiskTemperature {
    pub celsius: i16,
    /// Temperatura a la que el disco empieza a bajar su velocidad, si la informa.
    pub limit: Option<i16>,
}

/// Temperaturas por unidad ("C:\\" → 38 °C). Las escribe el hilo y las lee el Monitor.
pub type SharedDiskTemps = Arc<Mutex<HashMap<String, DiskTemperature>>>;

/// La temperatura de un disco cambia lento: con leerla cada 5 segundos alcanza.
const REFRESH: Duration = Duration::from_secs(5);

/// Lanza el hilo que actualiza `shared` cada pocos segundos.
pub fn spawn_disk_temp_thread(shared: SharedDiskTemps) {
    thread::spawn(move || {
        let mut disks = Disks::new();

        loop {
            // Si la isla no se ve, no hace falta molestar a los discos
            if !crate::island::is_on_screen() {
                thread::sleep(Duration::from_secs(1));
                continue;
            }

            // Volvemos a listar las unidades para incluir las USB que se conecten después
            disks.refresh(true);

            // Varias unidades pueden estar en el mismo disco físico (C: y D:): lo leemos una sola vez
            let mut by_physical: HashMap<u32, Option<DiskTemperature>> = HashMap::new();
            let mut temps = HashMap::new();

            for disk in disks.list() {
                let mount = disk.mount_point().to_string_lossy().into_owned();
                let Some(number) = windows::physical_drive_number(&mount) else { continue };
                let reading = *by_physical
                    .entry(number)
                    .or_insert_with(|| windows::read_temperature(number));
                if let Some(temp) = reading {
                    temps.insert(mount, temp);
                }
            }

            if let Ok(mut guard) = shared.lock() {
                *guard = temps;
            }

            thread::sleep(REFRESH);
        }
    });
}

#[cfg(windows)]
mod windows {
    use std::ffi::c_void;
    use std::mem::{size_of, zeroed};
    use std::ptr::null;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows_sys::Win32::System::IO::DeviceIoControl;
    use windows_sys::Win32::System::Ioctl::{
        IOCTL_STORAGE_GET_DEVICE_NUMBER, IOCTL_STORAGE_QUERY_PROPERTY, PropertyStandardQuery,
        STORAGE_DEVICE_NUMBER, STORAGE_PROPERTY_QUERY, STORAGE_TEMPERATURE_DATA_DESCRIPTOR,
        STORAGE_TEMPERATURE_INFO, StorageDeviceTemperatureProperty,
    };

    use super::DiskTemperature;

    /// Un handle de Windows que se cierra solo al salir de la función.
    struct Handle(HANDLE);

    impl Handle {
        /// Abre un dispositivo sin permisos de lectura ni escritura: así no hace falta
        /// ser administrador, y alcanza para hacerle preguntas.
        fn open(path: &str) -> Option<Self> {
            let wide: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
            let handle = unsafe {
                CreateFileW(
                    wide.as_ptr(),
                    0,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    null(),
                    OPEN_EXISTING,
                    0,
                    std::ptr::null_mut(),
                )
            };
            (handle != INVALID_HANDLE_VALUE).then_some(Self(handle))
        }

        /// Le envía una pregunta (`code`) al dispositivo y llena `output` con la respuesta.
        fn ioctl<I, O>(&self, code: u32, input: Option<&I>, output: &mut O) -> bool {
            let (in_ptr, in_size) = match input {
                Some(value) => (value as *const I as *const c_void, size_of::<I>() as u32),
                None => (null(), 0),
            };
            let mut returned = 0u32;
            let ok = unsafe {
                DeviceIoControl(
                    self.0,
                    code,
                    in_ptr,
                    in_size,
                    output as *mut O as *mut c_void,
                    size_of::<O>() as u32,
                    &mut returned,
                    std::ptr::null_mut(),
                )
            };
            ok != 0 && returned > 0
        }
    }

    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.0) };
        }
    }

    /// "C:\\" → número del disco físico (0 para `\\.\PhysicalDrive0`).
    pub fn physical_drive_number(mount_point: &str) -> Option<u32> {
        let letter = mount_point.trim_end_matches('\\');
        let volume = Handle::open(&format!(r"\\.\{letter}"))?;

        let mut number: STORAGE_DEVICE_NUMBER = unsafe { zeroed() };
        volume
            .ioctl::<(), _>(IOCTL_STORAGE_GET_DEVICE_NUMBER, None, &mut number)
            .then_some(number.DeviceNumber)
    }

    /// Respuesta de Windows con espacio para varios sensores (los NVMe pueden traer más de uno).
    #[repr(C)]
    struct TemperatureBuffer {
        descriptor: STORAGE_TEMPERATURE_DATA_DESCRIPTOR,
        _more_sensors: [STORAGE_TEMPERATURE_INFO; 15],
    }

    /// Temperatura del disco físico `number`, o `None` si el disco no la informa
    /// (algunos adaptadores USB, discos virtuales, etc.).
    pub fn read_temperature(number: u32) -> Option<DiskTemperature> {
        let drive = Handle::open(&format!(r"\\.\PhysicalDrive{number}"))?;

        let mut query: STORAGE_PROPERTY_QUERY = unsafe { zeroed() };
        query.PropertyId = StorageDeviceTemperatureProperty;
        query.QueryType = PropertyStandardQuery;

        let mut buffer: TemperatureBuffer = unsafe { zeroed() };
        if !drive.ioctl(IOCTL_STORAGE_QUERY_PROPERTY, Some(&query), &mut buffer) {
            return None;
        }

        let data = &buffer.descriptor;
        if data.InfoCount == 0 {
            return None;
        }
        // El primer sensor es la temperatura general del disco
        let celsius = data.TemperatureInfo[0].Temperature;
        // Valores absurdos = el disco no tiene sensor de verdad
        if !(1..=120).contains(&celsius) {
            return None;
        }

        // Preferimos el límite de "advertencia" (cuando empieza a frenarse), como en la GPU
        let limit = [data.WarningTemperature, data.CriticalTemperature]
            .into_iter()
            .find(|t| (30..=150).contains(t));

        Some(DiskTemperature { celsius, limit })
    }
}

/// En otros sistemas no leemos temperaturas de disco.
#[cfg(not(windows))]
mod windows {
    use super::DiskTemperature;

    pub fn physical_drive_number(_mount_point: &str) -> Option<u32> {
        None
    }

    pub fn read_temperature(_number: u32) -> Option<DiskTemperature> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Imprime la temperatura de cada unidad: `cargo test disk_temp -- --nocapture`
    #[test]
    fn print_disk_temperatures() {
        let disks = Disks::new_with_refreshed_list();
        for disk in disks.list() {
            let mount = disk.mount_point().to_string_lossy().into_owned();
            let number = windows::physical_drive_number(&mount);
            let temp = number.and_then(windows::read_temperature);
            println!(
                "{mount} → disco físico {number:?} → {:?} °C (límite {:?})",
                temp.map(|t| t.celsius),
                temp.and_then(|t| t.limit)
            );
        }
    }
}
