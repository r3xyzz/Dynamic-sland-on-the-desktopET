import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

interface TraySetting<T extends string> {
  /** Dónde se guarda en localStorage */
  key: string;
  /** Valores posibles; el primero es el que se usa si no hay nada guardado */
  options: readonly [T, ...T[]];
  /** Comando de Rust que marca la opción en el menú (recibe `mode`) */
  command: string;
  /** Evento que manda Rust cuando se elige otra opción en el menú */
  event: string;
}

/**
 * Una opción del menú de la bandeja (src-tauri/src/tray.rs) donde se elige un solo valor.
 * Se guarda en localStorage para recordarla la próxima vez que se abra la app.
 * `setting` tiene que ser una constante definida fuera del componente.
 */
export function useTraySetting<T extends string>(setting: TraySetting<T>): T {
  const [value, setValue] = useState(() => load(setting));

  useEffect(() => {
    // Al arrancar le decimos a Rust cuál estaba elegida
    invoke(setting.command, { mode: load(setting) }).catch(console.error);

    const unlisten = listen<T>(setting.event, (event) => {
      localStorage.setItem(setting.key, event.payload);
      setValue(event.payload);
    });
    return () => {
      unlisten.then((stop) => stop());
    };
  }, [setting]);

  return value;
}

function load<T extends string>({ key, options }: TraySetting<T>): T {
  const saved = localStorage.getItem(key);
  return options.find((option) => option === saved) ?? options[0];
}
