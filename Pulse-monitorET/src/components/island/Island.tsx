import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useHiddenSections } from "../../hooks/useHiddenSections";
import { useNowPlaying } from "../../hooks/useNowPlaying";
import { useSystemMonitor } from "../../hooks/useSystemMonitor";
import { IslandCompact } from "./IslandCompact";
import { IslandExpanded } from "./IslandExpanded";
import { IslandMusic } from "./IslandMusic";

/**
 * Tamaños de la isla en píxeles CSS.
 * La ventana (tauri.conf.json, 880×744) es un poco más grande para que quepa la sombra.
 * El alto de la isla abierta depende de las secciones visibles: se mide (ver abajo);
 * 704 es el alto con todas y el máximo que entra en la ventana.
 */
const COMPACT = { width: 440, height: 38 };
const COMPACT_MUSIC = { width: 172, height: 38 };
const EXPANDED_WIDTH = 840;
const EXPANDED_MAX_HEIGHT = 704;
const TOP_OFFSET = 8;

/** Pequeñas esperas para que no se abra o cierre por pasar el mouse rápido. */
const OPEN_DELAY_MS = 120;
const CLOSE_DELAY_MS = 300;

/** Tiempo mínimo de arrastre antes de volver a escuchar el mouse normalmente. */
const DRAG_GRACE_MS = 400;

/**
 * Fondo de la isla abierta, elegido en el menú de la bandeja (src-tauri/src/tray.rs).
 * Se guarda en localStorage para recordarlo la próxima vez que se abra la app.
 */
type Background = "solid" | "translucent" | "cover";
const BACKGROUND_KEY = "pulse-monitor.background";

function loadBackground(): Background {
  const saved = localStorage.getItem(BACKGROUND_KEY);
  return saved === "solid" || saved === "cover" ? saved : "translucent";
}

/** Qué muestra la isla cerrada. Se elige en la bandeja (submenú "Modo") y se recuerda igual que el fondo. */
type Mode = "specs" | "music";
const MODE_KEY = "pulse-monitor.mode";

function loadMode(): Mode {
  return localStorage.getItem(MODE_KEY) === "music" ? "music" : "specs";
}

export function Island() {
  const [expanded, setExpanded] = useState(false);
  const [background, setBackground] = useState<Background>(loadBackground);
  const [mode, setMode] = useState<Mode>(loadMode);
  const timer = useRef<number | undefined>(undefined);
  // Momento en que empezó el arrastre (null = no se está arrastrando)
  const dragStartedAt = useRef<number | null>(null);

  const { shows } = useHiddenSections();

  // Los procesos solo se leen con la isla abierta y si se muestran (ahorra CPU)
  const { info, snapshot, gpus, processes, history, error } = useSystemMonitor({
    withProcesses: expanded && shows("processes"),
  });
  // La música solo si se usa: en la isla cerrada (modo Música), en la tarjeta o de fondo
  const { media, cover, control } = useNowPlaying(
    expanded ? shows("player") || background === "cover" : mode === "music",
  );

  // Alto real de la isla abierta, medido cada vez que cambia su contenido
  const [expandedHeight, setExpandedHeight] = useState(EXPANDED_MAX_HEIGHT);
  const observer = useRef<ResizeObserver | null>(null);
  const measureExpanded = useCallback((node: HTMLDivElement | null) => {
    observer.current?.disconnect();
    if (!node) return;
    observer.current = new ResizeObserver(() => {
      setExpandedHeight(Math.min(Math.ceil(node.offsetHeight), EXPANDED_MAX_HEIGHT));
    });
    observer.current.observe(node);
  }, []);

  const size = useMemo(
    () => {
      if (expanded) return { width: EXPANDED_WIDTH, height: expandedHeight };
      return mode === "music" ? COMPACT_MUSIC : COMPACT;
    },
    [expanded, expandedHeight, mode],
  );

  // Fondo "Miniatura del reproductor": la carátula pasa a ser el fondo de la isla abierta
  // (y sale de la tarjeta). Si no suena nada o la app no manda carátula, queda semi-transparente.
  const coverBackground = background === "cover" && expanded && cover ? cover : null;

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

  // Modo y fondo: al arrancar le decimos a Rust cuál marcar en el menú,
  // y después escuchamos cuando el usuario elige otro.
  useEffect(() => {
    invoke("set_mode", { mode: loadMode() }).catch(console.error);

    const unlisten = listen<Mode>("mode-changed", (event) => {
      localStorage.setItem(MODE_KEY, event.payload);
      setMode(event.payload);
    });
    return () => {
      unlisten.then((stop) => stop());
    };
  }, []);

  useEffect(() => {
    invoke("set_background", { mode: loadBackground() }).catch(console.error);

    const unlisten = listen<Background>("background-changed", (event) => {
      localStorage.setItem(BACKGROUND_KEY, event.payload);
      setBackground(event.payload);
    });
    return () => {
      unlisten.then((stop) => stop());
    };
  }, []);

  // Limpiar el temporizador si el componente se desmonta
  useEffect(() => () => window.clearTimeout(timer.current), []);

  /** Ejecuta `action` después de `delay` ms, cancelando lo que estaba pendiente. */
  function schedule(action: () => void, delay: number) {
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(action, delay);
  }

  /** Al presionar la parte superior de la isla abierta: empezar a moverla. */
  function handleDragStart(event: React.MouseEvent) {
    // Solo con el botón izquierdo, y no si se presionó un botón (ej: la ✕)
    if (event.button !== 0 || (event.target as HTMLElement).closest("button")) return;

    dragStartedAt.current = Date.now();
    window.clearTimeout(timer.current); // que no se cierre mientras la movemos
    invoke("start_drag").catch(console.error);
  }

  /** Mientras Windows mueve la ventana, el navegador puede creer que el mouse "salió". */
  function handleMouseLeave() {
    if (dragStartedAt.current !== null) return; // estamos arrastrando: ignorar
    schedule(() => setExpanded(false), CLOSE_DELAY_MS);
  }

  /** El primer movimiento del mouse después de soltar indica que el arrastre terminó. */
  function handleMouseMove() {
    if (dragStartedAt.current !== null && Date.now() - dragStartedAt.current > DRAG_GRACE_MS) {
      dragStartedAt.current = null;
    }
  }

  function renderContent() {
    if (!expanded && mode === "music") return <IslandMusic media={media} cover={cover} />;
    if (error) return <div className="island-message error">⚠ {error}</div>;
    if (!info || !snapshot) return <div className="island-message">Cargando…</div>;
    if (expanded) {
      return (
        <IslandExpanded
          info={info}
          snapshot={snapshot}
          gpus={gpus}
          processes={processes}
          history={history}
          shows={shows}
          media={media}
          cover={cover}
          coverIsBackground={coverBackground !== null}
          onMediaControl={control}
          onDragStart={handleDragStart}
        />
      );
    }
    return <IslandCompact snapshot={snapshot} gpu={gpus[0]} />;
  }

  return (
    <div
      className={`island ${expanded ? "expanded" : ""} ${coverBackground ? "translucent" : background}`}
      style={{ width: size.width, height: size.height, top: TOP_OFFSET }}
      onMouseEnter={() => schedule(() => setExpanded(true), OPEN_DELAY_MS)}
      onMouseLeave={handleMouseLeave}
      onMouseMove={handleMouseMove}
    >
      {coverBackground && <div className="island-cover-bg" style={{ backgroundImage: `url("${coverBackground}")` }} />}
      {/* El contenido tiene el tamaño final fijo, así la isla lo "revela" al crecer.
          La `key` distinta hace que React lo vuelva a crear y la animación de entrada se repita. */}
      <div
        key={expanded ? "expanded" : mode}
        ref={expanded ? measureExpanded : undefined}
        className="island-content"
        // Abierta: alto automático según las secciones visibles (lo medimos arriba)
        style={{ width: size.width, height: expanded ? undefined : size.height }}
      >
        {renderContent()}
      </div>
    </div>
  );
}
