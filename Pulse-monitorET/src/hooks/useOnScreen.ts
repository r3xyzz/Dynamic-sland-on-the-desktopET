import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

/**
 * ¿Se ve la isla? Es false si está oculta o, en el modo isla "Escritorio", si otra ventana
 * la tapa (lo revisa src-tauri/src/island.rs). Sirve para no trabajar cuando nadie la mira.
 */
export function useOnScreen() {
  const [onScreen, setOnScreen] = useState(true);

  useEffect(() => {
    const unlisten = listen<boolean>("on-screen", (event) => setOnScreen(event.payload));
    // Por si cambió antes de que empezáramos a escuchar
    unlisten.then(() => invoke<boolean>("is_on_screen")).then(setOnScreen).catch(console.error);
    return () => {
      unlisten.then((stop) => stop());
    };
  }, []);

  return onScreen;
}
