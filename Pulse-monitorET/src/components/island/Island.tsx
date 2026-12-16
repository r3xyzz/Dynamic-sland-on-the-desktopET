import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useSystemMonitor } from "../../hooks/useSystemMonitor";
import { IslandCompact } from "./IslandCompact";
import { IslandExpanded } from "./IslandExpanded";

/**
 * Tamaños de la isla en píxeles CSS.
 * La ventana (tauri.conf.json, 880×640) es un poco más grande para que quepa la sombra.
 */
const COMPACT = { width: 440, height: 38 };
const EXPANDED = { width: 840, height: 580 };
const TOP_OFFSET = 8;

/** Pequeñas esperas para que no se abra o cierre por pasar el mouse rápido. */
const OPEN_DELAY_MS = 120;
const CLOSE_DELAY_MS = 300;

export function Island() {
  const [expanded, setExpanded] = useState(false);
  const timer = useRef<number | undefined>(undefined);

  // Los procesos solo se leen con la isla abierta (ahorra CPU)
  const { info, snapshot, gpus, processes, history, error } = useSystemMonitor({
    withProcesses: expanded,
  });

  const size = expanded ? EXPANDED : COMPACT;

  // Avisar a Rust qué parte de la ventana es la isla. Fuera de esa zona,
  // los clics pasan a las ventanas de abajo (ver src-tauri/src/island.rs).
  useEffect(() => {
    const zone = {
      x: (window.innerWidth - size.width) / 2,
      y: TOP_OFFSET,
      width: size.width,
      height: size.height,
    };
    invoke("set_hover_zone", { zone }).catch(console.error);
  }, [size]);

  // Limpiar el temporizador si el componente se desmonta
  useEffect(() => () => window.clearTimeout(timer.current), []);

  /** Ejecuta `action` después de `delay` ms, cancelando lo que estaba pendiente. */
  function schedule(action: () => void, delay: number) {
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(action, delay);
  }

  function renderContent() {
    if (error) return <div className="island-message error">⚠ {error}</div>;
    if (!info || !snapshot) return <div className="island-message">Cargando…</div>;
    if (expanded) {
      return (
        <IslandExpanded info={info} snapshot={snapshot} gpus={gpus} processes={processes} history={history} />
      );
    }
    return <IslandCompact snapshot={snapshot} gpu={gpus[0]} />;
  }

  return (
    <div
      className={`island ${expanded ? "expanded" : ""}`}
      style={{ width: size.width, height: size.height, top: TOP_OFFSET }}
      onMouseEnter={() => schedule(() => setExpanded(true), OPEN_DELAY_MS)}
      onMouseLeave={() => schedule(() => setExpanded(false), CLOSE_DELAY_MS)}
    >
      {/* El contenido tiene el tamaño final fijo, así la isla lo "revela" al crecer.
          La `key` distinta hace que React lo vuelva a crear y la animación de entrada se repita. */}
      <div
        key={expanded ? "expanded" : "compact"}
        className="island-content"
        style={{ width: size.width, height: size.height }}
      >
        {renderContent()}
      </div>
    </div>
  );
}
