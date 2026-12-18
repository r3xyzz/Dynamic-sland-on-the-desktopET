import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { SectionId } from "../types";

/**
 * Secciones de la isla abierta que el usuario ocultó desde el menú de la bandeja
 * ("Mostrar en la isla abierta", ver src-tauri/src/tray.rs).
 * Se guardan en localStorage para recordarlas la próxima vez que se abra la app.
 */
const HIDDEN_KEY = "pulse-monitor.hidden-sections";

function loadHidden(): SectionId[] {
  try {
    const saved = JSON.parse(localStorage.getItem(HIDDEN_KEY) ?? "[]");
    return Array.isArray(saved) ? saved : [];
  } catch {
    return [];
  }
}

export function useHiddenSections() {
  const [hidden, setHidden] = useState<SectionId[]>(loadHidden);

  useEffect(() => {
    // Al arrancar: que el menú desmarque las que estaban ocultas
    invoke("set_hidden_sections", { hidden: loadHidden() }).catch(console.error);

    const unlisten = listen<{ id: SectionId; visible: boolean }>("section-toggled", (event) => {
      const { id, visible } = event.payload;
      setHidden((prev) => {
        const next = visible ? prev.filter((s) => s !== id) : [...prev.filter((s) => s !== id), id];
        localStorage.setItem(HIDDEN_KEY, JSON.stringify(next));
        return next;
      });
    });
    return () => {
      unlisten.then((stop) => stop());
    };
  }, []);

  /** ¿Se muestra esta sección? */
  const shows = (id: SectionId) => !hidden.includes(id);
  return { hidden, shows };
}
