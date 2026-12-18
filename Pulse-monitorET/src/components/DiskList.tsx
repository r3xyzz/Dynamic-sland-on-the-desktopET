import type { DiskInfo } from "../types";
import { formatBytes } from "../utils/format";
import { diskTemperatureLevel } from "../utils/levels";

interface DiskListProps {
  disks: DiskInfo[];
}

export function DiskList({ disks }: DiskListProps) {
  return (
    <div>
      {disks.map((disk) => {
        const used = disk.totalSpace - disk.availableSpace;
        const percent = disk.totalSpace > 0 ? (used / disk.totalSpace) * 100 : 0;
        const label = disk.name || "Disco local";
        const drive = disk.mountPoint.replace(/\\$/, ""); // "C:\" -> "C:"
        // Amarillo desde 80% y rojo desde 90% (un disco al 70% es normal)
        const level = percent > 90 ? "danger" : percent > 80 ? "warn" : "";

        return (
          <div key={disk.mountPoint} className="disk">
            <div className="disk-header">
              <span>
                {label} ({drive})
                {disk.temperature !== null && (
                  <span
                    className={`badge disk-temp ${diskTemperatureLevel(disk)}`}
                    title={disk.temperatureLimit ? `Límite: ${disk.temperatureLimit} °C` : undefined}
                  >
                    {disk.temperature} °C
                  </span>
                )}
              </span>
              <span>
                <span className="muted">
                  {formatBytes(used)} / {formatBytes(disk.totalSpace)}
                </span>
                <span className={`disk-percent ${level}`}>{percent.toFixed(0)}%</span>
              </span>
            </div>
            <div className="bar">
              <div
                className={`bar-fill ${level}`}
                style={{ width: `${percent}%` }}
              />
            </div>
          </div>
        );
      })}
    </div>
  );
}

// Qué hace: una barra horizontal por disco. En tu JSON el disco C: venía con "name": "", así que disk.name || "Disco local" pone un nombre por defecto. Si el disco supera 90%, se agrega la clase danger y la barra se pone roja.
// What it does: a horizontal bar for each disk. In your JSON, the C: drive had “name”: ‘’, so `disk.name || “Local Disk”` sets a default name. If the disk exceeds 90% capacity, the “danger” class is added and the bar turns red.
