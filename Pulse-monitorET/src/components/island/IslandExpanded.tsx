import { invoke } from "@tauri-apps/api/core";
import type { History } from "../../hooks/useSystemMonitor";
import type { GpuInfo, MediaAction, MediaInfo, ProcessInfo, SectionId, Snapshot, SystemInfo } from "../../types";
import { formatBytes, formatPercent, formatUptime } from "../../utils/format";
import { temperatureLevel } from "../../utils/levels";
import { CoreGrid } from "../CoreGrid";
import { DiskList } from "../DiskList";
import { NowPlaying } from "../NowPlaying";
import { ProcessTable } from "../ProcessTable";
import { Sparkline } from "../Sparkline";
import { StatCard } from "../StatCard";

interface IslandExpandedProps {
  info: SystemInfo;
  snapshot: Snapshot;
  gpus: GpuInfo[];
  processes: ProcessInfo[];
  history: History;
  /** ¿Se muestra esta sección? (el usuario elige en el menú de la bandeja) */
  shows: (id: SectionId) => boolean;
  /** Lo que suena ahora, su carátula y los botones del reproductor */
  media: MediaInfo | null;
  cover: string | null;
  /** true si la carátula se está usando de fondo de la isla: no repetirla en la tarjeta */
  coverIsBackground: boolean;
  onMediaControl: (action: MediaAction) => void;
  /** Se llama al presionar la parte superior: desde ahí se arrastra la isla */
  onDragStart: (event: React.MouseEvent) => void;
}

/** La isla abierta: toda la información del sistema. */
export function IslandExpanded({
  info,
  snapshot,
  gpus,
  processes,
  history,
  shows,
  media,
  cover,
  coverIsBackground,
  onMediaControl,
  onDragStart,
}: IslandExpandedProps) {
  const memoryPercent = (snapshot.memoryUsed / Math.max(snapshot.memoryTotal, 1)) * 100;
  const gpu = gpus[0];
  // Cuántas tarjetas de arriba se ven, para repartir el ancho entre ellas
  const topCards = (["cpu", "memory", "gpu", "network"] as const).filter(shows).length;

  return (
    <div className="island-expanded">
      {/* Parte superior: se puede agarrar para mover la isla por el escritorio */}
      <header className="island-header" onMouseDown={onDragStart} title="Arrastra para mover">
        <div className="drag-handle" />
        <div>
          <h1>Pulse Monitor</h1>
          <p className="muted">
            {info.hostName} · {info.osName} {info.osVersion} · encendido hace {formatUptime(info.uptimeSecs)}
          </p>
        </div>
        <button className="close-button" title="Cerrar Pulse Monitor" onClick={() => invoke("exit_app")}>
          ✕
        </button>
      </header>

      {topCards > 0 && (
        <div className="grid" style={{ gridTemplateColumns: `repeat(${topCards}, minmax(0, 1fr))` }}>
          {shows("cpu") && (
            <StatCard
              title="CPU"
              value={formatPercent(snapshot.cpuUsage)}
              subtitle={`${info.cpuBrand} · ${info.cpuThreads} hilos`}
            >
              <Sparkline data={history.cpu} max={100} />
            </StatCard>
          )}

          {shows("memory") && (
            <StatCard
              title="Memoria"
              value={formatPercent(memoryPercent)}
              subtitle={`${formatBytes(snapshot.memoryUsed)} de ${formatBytes(snapshot.memoryTotal)}`}
            >
              <Sparkline data={history.memory} max={100} color="var(--accent-2)" />
            </StatCard>
          )}

          {shows("gpu") &&
            (gpu ? (
              <StatCard
                title="GPU"
                value={`${gpu.usage}%`}
                subtitle={`VRAM ${formatBytes(gpu.memoryUsed)} de ${formatBytes(gpu.memoryTotal)}`}
                badge={
                  <span
                    className={`badge ${temperatureLevel(gpu.temperature, gpu.temperatureLimit)}`}
                    title={gpu.temperatureLimit ? `Límite: ${gpu.temperatureLimit} °C` : undefined}
                  >
                    {gpu.temperature} °C
                  </span>
                }
              >
                <Sparkline data={history.gpu} max={100} color="var(--gpu)" />
              </StatCard>
            ) : (
              <StatCard title="GPU" value="—" subtitle="No se encontró una GPU NVIDIA" />
            ))}

          {shows("network") && (
            <StatCard
              title="Red"
              value={`↓ ${formatBytes(snapshot.netRxPerSec)}/s`}
              subtitle={`↑ ${formatBytes(snapshot.netTxPerSec)}/s`}
            >
              <Sparkline data={history.netRx} color="var(--accent-3)" />
            </StatCard>
          )}
        </div>
      )}

      {shows("player") && (
        <NowPlaying media={media} cover={cover} hideCover={coverIsBackground} onControl={onMediaControl} />
      )}

      {(shows("cores") || shows("disks")) && (
        // Si se ve solo una de las dos, ocupa todo el ancho
        <div className={`grid ${shows("cores") && shows("disks") ? "grid-2" : ""}`}>
          {shows("cores") && (
            <section className="card">
              <header className="card-title">Uso por hilo</header>
              <CoreGrid cores={snapshot.cpuPerCore} />
            </section>
          )}
          {shows("disks") && (
            <section className="card">
              <header className="card-title">Discos</header>
              <DiskList disks={snapshot.disks} />
            </section>
          )}
        </div>
      )}

      {shows("processes") && (
        <section className="card">
          <header className="card-title">Procesos con más CPU</header>
          <ProcessTable processes={processes} />
        </section>
      )}
    </div>
  );
}
