import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { MediaAction, MediaInfo } from "../types";

/**
 * Lo que suena ahora (ver src-tauri/src/media.rs).
 * Solo pregunta mientras `enabled` sea true (la isla abierta), para no gastar de más.
 */
export function useNowPlaying(enabled: boolean, intervalMs = 1000) {
  const [media, setMedia] = useState<MediaInfo | null>(null);
  const [cover, setCover] = useState<string | null>(null);
  // Carátula que ya tenemos, para pedirla solo cuando cambia (pesa varios KB)
  const coverId = useRef(0);

  const refresh = useCallback(async () => {
    try {
      const info = await invoke<MediaInfo | null>("get_media");
      setMedia(info);

      const newCoverId = info?.coverId ?? 0;
      if (newCoverId !== coverId.current) {
        coverId.current = newCoverId;
        setCover(newCoverId === 0 ? null : await invoke<string | null>("get_media_cover"));
      }
    } catch (e) {
      console.error(e);
    }
  }, []);

  useEffect(() => {
    if (!enabled) return;
    refresh();
    const id = setInterval(refresh, intervalMs);
    return () => clearInterval(id);
  }, [enabled, intervalMs, refresh]);

  /** Botones: avisar a Rust y refrescar enseguida para ver el cambio. */
  const control = useCallback(
    async (action: MediaAction) => {
      try {
        await invoke("media_control", { action });
        window.setTimeout(refresh, 400);
      } catch (e) {
        console.error(e);
      }
    },
    [refresh],
  );

  return { media, cover, control };
}
