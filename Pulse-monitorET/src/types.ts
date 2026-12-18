// Estas interfaces son el "espejo" de los structs de Rust (models.rs).
// Si cambias un struct en Rust, actualiza también su interfaz aquí.

export interface SystemInfo {
  osName: string;
  osVersion: string;
  hostName: string;
  cpuBrand: string;
  cpuThreads: number;
  totalMemory: number;
  uptimeSecs: number;
}

export interface DiskInfo {
  name: string;
  mountPoint: string;
  totalSpace: number;
  availableSpace: number;
  /** °C, o null si el disco no la informa (algunos USB, discos virtuales) */
  temperature: number | null;
  temperatureLimit: number | null;
}

export interface Snapshot {
  cpuUsage: number;
  cpuPerCore: number[];
  memoryUsed: number;
  memoryTotal: number;
  swapUsed: number;
  swapTotal: number;
  netRxPerSec: number;
  netTxPerSec: number;
  disks: DiskInfo[];
}

export interface ProcessInfo {
  pid: number;
  name: string;
  cpuUsage: number;
  memory: number;
}

/** Lo que suena ahora (Spotify, YouTube en el navegador...). Espejo de MediaInfo en models.rs. */
export interface MediaInfo {
  app: string;
  title: string;
  artist: string;
  album: string;
  isPlaying: boolean;
  /** null si la app no informa la posición o la duración (ej: transmisiones en vivo) */
  positionMs: number | null;
  durationMs: number | null;
  canPlayPause: boolean;
  canNext: boolean;
  canPrevious: boolean;
  /** Cambia cuando cambia la carátula; 0 = sin carátula */
  coverId: number;
}

/** Secciones de la isla abierta que se pueden ocultar (mismos IDs que SECTIONS en tray.rs). */
export type SectionId = "cpu" | "memory" | "gpu" | "network" | "player" | "cores" | "disks" | "processes";

export type MediaAction = "play-pause" | "next" | "previous";

export interface GpuInfo {
  name: string;
  usage: number;
  temperature: number;
  temperatureLimit: number | null;
  memoryUsed: number;
  memoryTotal: number;
}

// Qué hace: le dice a TypeScript qué forma tiene el JSON que llega de Rust. Así, si escribes snapshot.cpuUsge (mal escrito), VS Code te avisa antes de ejecutar. Los nombres van en camelCase gracias al rename_all que pusimos en Rust.
// What it does: It tells TypeScript what format the JSON coming from Rust has. That way, if you type `snapshot.cpuUsge` (misspelled), VS Code will warn you before running the code. The names are in camelCase thanks to the `rename_all` function we added in Rust.
