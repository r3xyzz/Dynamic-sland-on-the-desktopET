import "./App.css";
import { useSystemMonitor } from "./hooks/useSystemMonitor";
import { StatCard } from "./components/StatCard";
import { Sparkline } from "./components/Sparkline";
import { CoreGrid } from "./components/CoreGrid";
import { DiskList } from "./components/DiskList";
import { ProcessTable } from "./components/ProcessTable";
import { TemperatureList } from "./components/TemperatureList";
import { formatBytes, formatPercent, formatUptime } from "./utils/format";

function App() {
  const { info, snapshot, processes, temperatures, history, error } = useSystemMonitor();

  if (error) return <div className="status error">Error: {error}</div>;
  if (!info || !snapshot) return <div className="status">Cargando…</div>;

  const memoryPercent = (snapshot.memoryUsed / Math.max(snapshot.memoryTotal, 1)) * 100;

  return (
    <main className="app">
      <header className="topbar">
        <div>
          <h1>Pulse Monitor</h1>
          <p className="muted">
            {info.hostName} · {info.osName} {info.osVersion}
          </p>
        </div>
        <p className="muted">Encendido hace {formatUptime(info.uptimeSecs)}</p>
      </header>

      <div className="grid">
        <StatCard
          title="CPU"
          value={formatPercent(snapshot.cpuUsage)}
          subtitle={`${info.cpuBrand} · ${info.cpuThreads} hilos`}
        >
          <Sparkline data={history.cpu} max={100} />
        </StatCard>

        <StatCard
          title="Memoria"
          value={formatPercent(memoryPercent)}
          subtitle={`${formatBytes(snapshot.memoryUsed)} de ${formatBytes(snapshot.memoryTotal)}`}
        >
          <Sparkline data={history.memory} max={100} color="var(--accent-2)" />
        </StatCard>

        <StatCard
          title="Red"
          value={`↓ ${formatBytes(snapshot.netRxPerSec)}/s`}
          subtitle={`↑ ${formatBytes(snapshot.netTxPerSec)}/s`}
        >
          <Sparkline data={history.netRx} color="var(--accent-3)" />
        </StatCard>
      </div>

      <div className="grid grid-3">
        <section className="card">
          <header className="card-title">Uso por hilo</header>
          <CoreGrid cores={snapshot.cpuPerCore} />
        </section>
        <section className="card">
          <header className="card-title">Discos</header>
          <DiskList disks={snapshot.disks} />
        </section>
        <section className="card">
          <header className="card-title">Temperaturas</header>
          <TemperatureList temperatures={temperatures} />
        </section>
      </div>

      <section className="card">
        <header className="card-title">Procesos con más CPU</header>
        <ProcessTable processes={processes} />
      </section>
    </main>
  );
}

export default App;

// Qué hace: arma la pantalla. Fíjate en los "early returns": si hay error, muestra el error; si los datos aún no llegan, muestra "Cargando…". Después de esos dos if, TypeScript sabe que info y snapshot ya no son null, así que puedes usarlos sin ?..
// What it does: builds the screen. Notice the “early returns”: if there’s an error, it shows the error; if the data hasn’t arrived yet, it shows “Loading…”. After those two `if` statements, TypeScript knows that `info` and `snapshot` are no longer null, so you can use them without `?`.