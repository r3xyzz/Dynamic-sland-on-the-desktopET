import type { GpuInfo, Snapshot } from "../../types";
import { MiniRing } from "../MiniRing";
import {
  diskTemperatureLevel,
  diskUsedPercent,
  driveLabel,
  systemDisk,
  temperatureLevel,
  usageLevel,
  type Level,
} from "../../utils/levels";

interface IslandCompactProps {
  snapshot: Snapshot;
  /** undefined si no hay GPU NVIDIA */
  gpu?: GpuInfo;
}

/** La píldora cerrada: un anillo + porcentaje por componente. */
export function IslandCompact({ snapshot, gpu }: IslandCompactProps) {
  const memoryPercent = (snapshot.memoryUsed / Math.max(snapshot.memoryTotal, 1)) * 100;
  const disk = systemDisk(snapshot.disks);

  return (
    <div className="island-compact">
      <Metric label="CPU" percent={snapshot.cpuUsage} color="var(--accent)" />
      <Metric label="RAM" percent={memoryPercent} color="var(--accent-2)" />
      {gpu && (
        <Metric
          label="GPU"
          percent={gpu.usage}
          color="var(--gpu)"
          extra={`${gpu.temperature}°`}
          extraLevel={temperatureLevel(gpu.temperature, gpu.temperatureLimit)}
        />
      )}
      {disk && (
        <Metric
          label={driveLabel(disk)}
          percent={diskUsedPercent(disk)}
          color="var(--accent-3)"
          extra={disk.temperature !== null ? `${disk.temperature}°` : undefined}
          extraLevel={diskTemperatureLevel(disk)}
        />
      )}
    </div>
  );
}

interface MetricProps {
  label: string;
  percent: number;
  color: string;
  /** Dato extra al final, ej: la temperatura de la GPU o del disco */
  extra?: string;
  extraLevel?: Level;
}

function Metric({ label, percent, color, extra, extraLevel = "ok" }: MetricProps) {
  return (
    <div className="metric">
      <MiniRing percent={percent} color={color} level={usageLevel(percent)} />
      <span className="metric-label">{label}</span>
      <span className="metric-value">{percent.toFixed(0)}%</span>
      {extra && <span className={`metric-extra ${extraLevel}`}>{extra}</span>}
    </div>
  );
}
