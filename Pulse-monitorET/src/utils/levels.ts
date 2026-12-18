import type { DiskInfo } from "../types";

/** Nivel de alerta de un valor: verde, amarillo o rojo. */
export type Level = "ok" | "warn" | "danger";

/** Para porcentajes de uso: amarillo desde 70%, rojo desde 90%. */
export function usageLevel(percent: number): Level {
  if (percent >= 90) return "danger";
  if (percent >= 70) return "warn";
  return "ok";
}

/** Para temperaturas: qué tan cerca está de su límite (si no se conoce, 100 °C). */
export function temperatureLevel(celsius: number, limit: number | null): Level {
  const ratio = celsius / (limit ?? 100);
  if (ratio >= 0.9) return "danger";
  if (ratio >= 0.75) return "warn";
  return "ok";
}

/** Nivel de la temperatura de un disco. Si no informa su límite, usamos 70 °C. */
export function diskTemperatureLevel(disk: DiskInfo): Level {
  return temperatureLevel(disk.temperature ?? 0, disk.temperatureLimit ?? 70);
}

/** Porcentaje usado de un disco. */
export function diskUsedPercent(disk: DiskInfo): number {
  if (disk.totalSpace <= 0) return 0;
  return ((disk.totalSpace - disk.availableSpace) / disk.totalSpace) * 100;
}

/** El disco de Windows (C:), o el primero si no se encuentra. */
export function systemDisk(disks: DiskInfo[]): DiskInfo | undefined {
  return disks.find((d) => d.mountPoint.toUpperCase().startsWith("C:")) ?? disks[0];
}

/** "C:\" -> "C:" */
export function driveLabel(disk: DiskInfo): string {
  return disk.mountPoint.replace(/\\$/, "");
}
