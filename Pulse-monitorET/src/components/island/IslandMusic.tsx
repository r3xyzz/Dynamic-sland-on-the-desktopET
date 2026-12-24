import { useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { MediaInfo } from "../../types";

/** Cuántas barras tiene el espectro (las mismas que BARS en src-tauri/src/spectrum.rs). */
const BARS = 20;

interface IslandMusicProps {
  media: MediaInfo | null;
  /** Carátula como data URL, o null si la app no manda */
  cover: string | null;
}

/** La píldora cerrada en modo Música: la carátula en un círculo y el espectro de lo que suena. */
export function IslandMusic({ media, cover }: IslandMusicProps) {
  const spectrum = useRef<HTMLDivElement>(null);
  const playing = media?.isPlaying ?? false;

  // Rust manda el nivel (0 a 100) de cada barra ~30 veces por segundo, solo mientras suena algo.
  // Cambiamos el alto directo en el DOM: pasar por el estado de React sería trabajo de más.
  useEffect(() => {
    if (!playing || !spectrum.current) return;
    const bars = Array.from(spectrum.current.children) as HTMLElement[];
    let active = true;

    invoke("set_spectrum", { enabled: true }).catch(console.error);
    const unlisten = listen<number[]>("spectrum", (event) => {
      if (!active) return;
      bars.forEach((bar, i) => (bar.style.height = `${event.payload[i]}%`));
    });

    return () => {
      active = false;
      invoke("set_spectrum", { enabled: false }).catch(console.error);
      unlisten.then((stop) => stop());
      bars.forEach((bar) => (bar.style.height = ""));
    };
  }, [playing]);

  return (
    <div className={`island-music ${playing ? "" : "paused"}`}>
      {cover ? <img className="im-cover" src={cover} alt="" /> : <div className="im-cover placeholder">♪</div>}
      <div className="im-spectrum" ref={spectrum} aria-hidden="true">
        {Array.from({ length: BARS }, (_, i) => (
          <span key={i} />
        ))}
      </div>
    </div>
  );
}
