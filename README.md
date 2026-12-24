<div align="center">

<img src="docs/img/logo.png" alt="Logo de Pulse Monitor" width="140" />

# Pulse Monitor

**Monitor del sistema para Windows con forma de isla dinámica.**<br>
CPU, RAM, GPU y disco siempre a la vista en una píldora arriba de la pantalla. Pasa el mouse por encima y se despliega con toda la información.

[![Descargar para Windows](https://img.shields.io/badge/Descargar_para_Windows-c81e28?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/r3xyzz/pulse-monitorET/releases/latest)

[![Versión](https://img.shields.io/github/v/release/r3xyzz/pulse-monitorET?color=c81e28&label=versi%C3%B3n)](https://github.com/r3xyzz/pulse-monitorET/releases/latest) [![Descargas](https://img.shields.io/github/downloads/r3xyzz/pulse-monitorET/total?color=c81e28&label=descargas)](https://github.com/r3xyzz/pulse-monitorET/releases) ![Windows 10 | 11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?logo=windows&logoColor=white) [![Release](https://github.com/r3xyzz/pulse-monitorET/actions/workflows/release.yml/badge.svg)](https://github.com/r3xyzz/pulse-monitorET/actions/workflows/release.yml) [![VirusTotal](https://img.shields.io/badge/VirusTotal-3%2F68_falsos_positivos-394EFF?logo=virustotal&logoColor=white)](https://www.virustotal.com/gui/file/6abd08437bf05162ffa4f95a0ee353a84b0f11ad817022a61796cb61d907b9ab)

</div>

---

## Así se ve

**Cerrada:** una píldora con el uso de cada componente.

<p align="center">
  <img src="docs/img/isla-cerrada.png" alt="Isla cerrada: CPU, RAM, GPU con temperatura y disco C:" width="560" />
</p>

**Abierta:** al pasar el mouse se despliega con animación y muestra todo.

<p align="center">
  <img src="docs/img/isla-abierta.png" alt="Isla abierta con gráficos de CPU, memoria, GPU, red, uso por hilo, discos y procesos" width="760" />
</p>

<sub>Capturas con datos de ejemplo.</sub>

## Características

- 🏝️ **Isla dinámica**: píldora negra arriba al centro de la pantalla, siempre encima de las demás ventanas, que se despliega al pasar el mouse.
- 🖱️ **No estorba**: cuando está cerrada, los clics alrededor de la píldora pasan a las ventanas de abajo.
- 📊 **En vivo, cada segundo**:
  - **CPU**: uso total, uso por cada hilo y gráfico del último minuto.
  - **Memoria**: uso y gráfico.
  - **GPU NVIDIA**: uso, temperatura (con su límite) y VRAM.
  - **Red**: velocidad de bajada y subida.
  - **Discos**: espacio usado, % y temperatura de todos los discos conectados (NVMe, SSD y discos duros).
  - **Procesos** que más CPU consumen.
- 🎵 **Reproduciendo ahora** (en la isla abierta): la canción o el video que suena en Spotify, YouTube, YouTube Music u otra app, con carátula, barra de progreso y botones anterior / pausa / siguiente.
- 🎧 **Modo Música**: en el menú de la bandeja, "Modo" cambia lo que muestra la isla cerrada: las especificaciones del PC o la carátula de lo que suena con un espectro que se mueve con el sonido real.
- 🪟 **Modo isla**: "Superpuesta" (siempre encima de las demás ventanas) o "Escritorio" (pegada al fondo: solo se ve en el escritorio, también con Win+D, y no estorba a otras apps).
- 🎨 **Colores de alerta**: verde, amarillo y rojo según qué tan cargado está cada componente.
- ✋ **Se puede mover**: abierta, agárrala de la parte superior y llévala a cualquier parte, incluso a otro monitor.
- 🔔 **Ícono en la bandeja del sistema** (junto al reloj): mostrar/ocultar, volver arriba al centro (en el monitor donde está la isla), elegir el fondo (negro, semi-transparente o la carátula de lo que suena), **iniciar con Windows** o salir.
- 🧩 **Personalizable**: en "Mostrar en la isla abierta" eliges qué secciones ver (CPU, memoria, GPU, red, reproductor, uso por hilo, discos y procesos). La isla se ajusta al tamaño de lo que dejas.
- 📌 **Isla oculta, datos a la vista**: al ocultar la isla, CPU, RAM y GPU aparecen como íconos con su porcentaje en la bandeja.
- 1️⃣ **Una sola isla**: si abres la app cuando ya está abierta, muestra la que ya tenías en vez de abrir otra.
- 🔄 **Se actualiza sola**: "Buscar actualizaciones" en el menú de la bandeja descarga e instala la última versión de GitHub, verificando su firma digital.
- 🪶 **Liviana**: menos del 0,5 % de la CPU mostrando las especificaciones y cerca del 1 % con el espectro de música (medido en un PC de 16 hilos). Cuando no se ve, descansa. Usa unos 200 MB de RAM contando el WebView de Windows, y el instalador pesa ~2.6 MB.

## Descargar e instalar

1. Ve a la [última versión](https://github.com/r3xyzz/pulse-monitorET/releases/latest).
2. Descarga uno de estos archivos:

   | Archivo | Para qué |
   |---|---|
   | `Pulse.Monitor_x.x.x_x64-setup.exe` | **Recomendado.** Instalador normal. |
   | `Pulse.Monitor_x.x.x_x64_en-US.msi` | Instalador `.msi`. |
   | `Pulse.Monitor_x.x.x_x64_portable.exe` | Sin instalar: descargar y abrir. |

3. Si aparece **"Windows protegió su PC"**, haz clic en **Más información → Ejecutar de todas formas**. Aparece porque la app no tiene firma digital, que es de pago.

> 🛡️ **Análisis de VirusTotal:** el instalador de la v0.2.0 da **3/68** ([ver análisis](https://www.virustotal.com/gui/file/6abd08437bf05162ffa4f95a0ee353a84b0f11ad817022a61796cb61d907b9ab)). Son falsos positivos de motores heurísticos y de *machine learning* (Sophos "Generic ML PUA", Arctic Wolf y SecureAge), habituales en ejecutables nuevos y sin firma digital. Los otros 65 antivirus, entre ellos BitDefender, CrowdStrike, Avast y ClamAV, no detectan nada. El código es abierto y cada Release se compila con GitHub Actions directamente desde este repositorio.

**Requisitos:** Windows 10 u 11 de 64 bits. Los datos de GPU requieren una tarjeta **NVIDIA**.

## Cómo funciona

La app está hecha con **[Tauri 2](https://tauri.app)**: el backend en **Rust** lee el hardware y el frontend en **React + TypeScript** lo dibuja. A diferencia de Electron, usa el WebView2 que ya trae Windows, por eso pesa tan poco.

```mermaid
flowchart LR
    subgraph Rust["Backend · Rust"]
        S["sysinfo<br/>CPU, RAM, discos,<br/>red, procesos"]
        N["NVML<br/>GPU NVIDIA"]
        I["Hilo de la isla<br/>click-through cada 50 ms"]
        T["Ícono de bandeja"]
    end
    subgraph UI["Frontend · React + TypeScript"]
        H["useSystemMonitor()<br/>pide datos cada 1 s"]
        C["Isla cerrada<br/>anillos de progreso"]
        E["Isla abierta<br/>gráficos SVG, tablas"]
    end
    S -- "invoke('get_snapshot')" --> H
    N -- "invoke('get_gpus')" --> H
    H --> C
    H --> E
    E -- "set_hover_zone / start_drag" --> I
```

Algunos detalles técnicos:

- **Comandos de Tauri**: cada función Rust con `#[tauri::command]` se llama desde React con `invoke(...)` y devuelve los datos como JSON gracias a `serde`.
- **Click-through**: la ventana es transparente y más grande que la isla. Un hilo de Rust revisa dónde está el mouse y activa `set_ignore_cursor_events` cuando está fuera de la isla.
- **Hilos en segundo plano**: la GPU y la temperatura de los discos se leen en sus propios hilos y el resultado se comparte con `Arc<Mutex<...>>`, así la interfaz nunca espera al driver.
- **Espectro de audio**: un hilo de Rust escucha lo que sale por los parlantes (WASAPI *loopback*, sin micrófono), calcula las frecuencias con una FFT y manda el nivel de cada barra a React unas 30 veces por segundo. Solo trabaja mientras se ve; el audio no se guarda ni se envía a ningún lado.
- **Modo Escritorio**: un hilo mantiene la ventana justo encima de la del escritorio en el orden de Windows. Si otra ventana tapa la isla, React y los hilos que leen el hardware se pausan hasta que se vuelva a ver.
- **Animaciones baratas**: lo que cambia cada segundo se mueve en 6 pasos (`steps(6)`) en vez de redibujarse a los Hz de la pantalla.
- **Gráficos sin librerías**: los sparklines y los anillos son SVG dibujados a mano.
- **CI/CD**: con cada etiqueta `v*`, GitHub Actions compila la app en Windows, firma el instalador y publica el Release automáticamente.
- **Actualizaciones**: la app lee `latest.json` del último Release, descarga el instalador nuevo y comprueba su firma con la clave pública antes de instalarlo (`tauri-plugin-updater`).

## Compilar desde el código

**Requisitos:** [Node.js](https://nodejs.org) LTS, [Rust](https://rustup.rs) y Microsoft C++ Build Tools (ver la [guía de Tauri](https://tauri.app/start/prerequisites/)).

```powershell
git clone https://github.com/r3xyzz/pulse-monitorET.git
cd pulse-monitorET/Pulse-monitorET
npm install
npm run tauri dev      # modo desarrollo, se recarga al guardar
npm run tauri build    # genera el .exe y los instaladores en src-tauri/target/release
```

`tauri build` firma las actualizaciones, así que necesita la clave privada. Si no la tienes, genera una propia con `npx tauri signer generate -w $HOME\.tauri\pulse-monitor.key` y pon la clave pública en `plugins.updater.pubkey` de `tauri.conf.json`. Luego, antes de compilar:

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content -Raw $HOME\.tauri\pulse-monitor.key
```

### Publicar una versión nueva

1. Cambia `"version"` en `Pulse-monitorET/src-tauri/tauri.conf.json`.
2. Haz commit y crea la etiqueta:
   ```powershell
   git tag v0.2.0
   git push origin v0.2.0
   ```
3. GitHub Actions compila y publica el Release solo, en unos 5 minutos.

## Estructura del proyecto

```
Pulse-monitorET/
├── src/                          # Frontend (React + TypeScript)
│   ├── components/
│   │   ├── island/               # Isla: contenedor, vista cerrada y abierta
│   │   ├── MiniRing.tsx          # Anillo de progreso
│   │   ├── Sparkline.tsx         # Mini gráfico de línea en SVG
│   │   └── ...                   # Tarjetas, discos, núcleos, procesos
│   ├── hooks/useSystemMonitor.ts # Pide los datos a Rust cada segundo
│   └── utils/                    # Formato de bytes/%, niveles de alerta
└── src-tauri/                    # Backend (Rust)
    ├── src/
    │   ├── monitor.rs            # CPU, RAM, red, discos, procesos (sysinfo)
    │   ├── gpu.rs                # GPU NVIDIA (NVML)
    │   ├── disk_temp.rs          # Temperatura de los discos (API de Windows)
    │   ├── media.rs              # Lo que suena ahora y sus botones (API multimedia de Windows)
    │   ├── island.rs             # Posición y click-through de la ventana
    │   ├── tray.rs               # Ícono y menú de la bandeja
    │   ├── tray_stats.rs         # CPU/RAM/GPU como íconos en la bandeja con la isla oculta
    │   ├── updater.rs            # "Buscar actualizaciones" desde GitHub
    │   └── commands.rs           # Funciones que React puede llamar
    └── tauri.conf.json           # Configuración de la ventana y el instalador
```

## Limitaciones conocidas

- **Temperatura de CPU**: Windows no la entrega sin un driver de kernel, así que no se muestra.
- **GPU**: solo tarjetas NVIDIA, a través de NVML, que viene con el driver.
- **Sin firma digital**: Windows SmartScreen muestra un aviso la primera vez, y algunos antivirus heurísticos lo marcan como sospechoso (falso positivo, ver [análisis de VirusTotal](https://www.virustotal.com/gui/file/6abd08437bf05162ffa4f95a0ee353a84b0f11ad817022a61796cb61d907b9ab)).

## Tecnologías

![Tauri](https://img.shields.io/badge/Tauri_2-24C8D8?logo=tauri&logoColor=white) ![Rust](https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white) ![React](https://img.shields.io/badge/React_19-20232A?logo=react&logoColor=61DAFB) ![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?logo=typescript&logoColor=white) ![Vite](https://img.shields.io/badge/Vite-646CFF?logo=vite&logoColor=white) ![GitHub Actions](https://img.shields.io/badge/GitHub_Actions-2088FF?logo=githubactions&logoColor=white)

---

<div align="center">
Hecho por <a href="https://github.com/r3xyzz">r3xyzz</a>
</div>
