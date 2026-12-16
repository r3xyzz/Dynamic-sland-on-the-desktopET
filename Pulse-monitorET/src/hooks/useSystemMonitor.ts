import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { ProcessInfo, Snapshot, SystemInfo, TemperatureReading } from "../types";

/** Cuántos puntos guardamos para los gráficos (60 = último minuto). */
export const HISTORY_SIZE = 60;

export interface History {
  cpu: number[];
  memory: number[];
  netRx: number[];
}

/** Agrega un valor al final y descarta los más viejos. */
function pushLimited(list: number[], value: number): number[] {
  return [...list, value].slice(-HISTORY_SIZE);
}

export function useSystemMonitor(intervalMs = 1000) {
  const [info, setInfo] = useState<SystemInfo | null>(null);
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [processes, setProcesses] = useState<ProcessInfo[]>([]);
  const [temperatures, setTemperatures] = useState<TemperatureReading[]>([]);
  const [history, setHistory] = useState<History>({ cpu: [], memory: [], netRx: [] });
  const [error, setError] = useState<string | null>(null);

  // 1) Datos fijos: se piden una sola vez al montar el componente
  useEffect(() => {
    invoke<SystemInfo>("get_system_info")
      .then(setInfo)
      .catch((e) => setError(String(e)));
  }, []);

  // 2) Datos en vivo: se piden cada `intervalMs`
  useEffect(() => {
    let cancelled = false;

    async function tick() {
      try {
        const [snap, procs, temps] = await Promise.all([
          invoke<Snapshot>("get_snapshot"),
          invoke<ProcessInfo[]>("get_top_processes", { limit: 8 }),
          invoke<TemperatureReading[]>("get_temperatures"),
        ]);
        if (cancelled) return;

        setSnapshot(snap);
        setProcesses(procs);
        setTemperatures(temps);
        setError(null);
        setHistory((prev) => ({
          cpu: pushLimited(prev.cpu, snap.cpuUsage),
          memory: pushLimited(prev.memory, (snap.memoryUsed / Math.max(snap.memoryTotal, 1)) * 100),
          netRx: pushLimited(prev.netRx, snap.netRxPerSec),
        }));
      } catch (e) {
        if (!cancelled) setError(String(e));
      }
    }

    tick();
    const id = setInterval(tick, intervalMs);

    // Limpieza: se ejecuta cuando el componente se desmonta
    return () => {
      cancelled = true;
      clearInterval(id);
    };
  }, [intervalMs]);

  return { info, snapshot, processes, temperatures, history, error };
}

// Qué hace (el archivo más importante del front):
// What it does (the most important file of the front-end):
// Un custom hook es una función que empieza con use y agrupa estado y efectos. Así App.tsx queda limpio.
// Primer useEffect, con []: corre una sola vez al abrir la app, porque la marca de CPU o el nombre del PC no cambian.
// Segundo useEffect: crea un setInterval que llama a Rust cada segundo. Promise.all pide snapshot y procesos al mismo tiempo en vez de uno tras otro.
// invoke<Snapshot>(...): el <Snapshot> le dice a TypeScript qué tipo de dato va a llegar.
// Historial: cada segundo agregamos un valor y .slice(-60) deja solo los últimos 60. Así el gráfico muestra el último minuto.
// setHistory((prev) => ...): usamos la versión con función porque el nuevo valor depende del anterior. Es la forma correcta en React.
// return () => {...} es la limpieza: si el componente desaparece, detiene el intervalo. cancelled evita guardar datos que llegan después de eso. Sin esto tendrías fugas de memoria, un error clásico que preguntan en entrevistas.

//// What it does (the most important file in the front-end):
// A custom hook is a function that starts with "use" and groups together state and effects. This keeps App.tsx clean.
// First useEffect, with []: runs only once when the application opens, because the CPU model or PC name do not change.
// Second useEffect: creates a setInterval that calls Rust every second. Promise.all requests snapshots and processes simultaneously, rather than one after the other.
// invoke<Snapshot>(...): the <Snapshot> tells TypeScript what data type to expect.
// History: every second, we add a value, and .slice(-60) retains only the last 60 entries. This ensures the chart displays the most recent minute.
// setHistory((prev) => ...): we use the functional update pattern because the new value depends on the previous one—this is the correct approach in React.
// return () => {...} handles cleanup: if the component is unmounted, the interval is cleared. The "cancelled" flag prevents data from being saved after the component is gone. Without this, memory leaks could occur—a classic issue often brought up in technical interviews.