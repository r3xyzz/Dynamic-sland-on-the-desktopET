import type { MediaAction, MediaInfo } from "../types";
import { formatDuration } from "../utils/format";

interface NowPlayingProps {
  media: MediaInfo | null;
  /** Carátula como data URL, o null si la app no manda */
  cover: string | null;
  /** La carátula ya es el fondo de la isla (fondo "Miniatura del reproductor") */
  hideCover?: boolean;
  onControl: (action: MediaAction) => void;
}

/** Tarjeta "Reproduciendo": carátula, canción, barra de progreso y botones. */
export function NowPlaying({ media, cover, hideCover = false, onControl }: NowPlayingProps) {
  if (!media) {
    return (
      <section className="card now-playing empty">
        <div className="np-cover placeholder">♪</div>
        <div className="np-info">
          <div className="card-title">Reproduciendo</div>
          <div className="muted">No se está reproduciendo nada. Pon música en Spotify, YouTube u otra app.</div>
        </div>
      </section>
    );
  }

  const { positionMs, durationMs } = media;
  const hasTimeline = positionMs !== null && durationMs !== null && durationMs > 0;
  const progress = hasTimeline ? Math.min((positionMs / durationMs) * 100, 100) : 0;
  const subtitle = [media.artist, media.album].filter(Boolean).join(" · ");

  return (
    <section className="card now-playing">
      {hideCover ? null : cover ? (
        <img className="np-cover" src={cover} alt="" />
      ) : (
        <div className="np-cover placeholder">♪</div>
      )}

      <div className="np-info">
        <div className="card-title">
          <span>{media.isPlaying ? "Reproduciendo" : "En pausa"}</span>
          <span className="badge np-app">{media.app}</span>
        </div>
        <div className="np-title" title={media.title}>
          {media.title}
        </div>
        {subtitle && (
          <div className="np-artist" title={subtitle}>
            {subtitle}
          </div>
        )}
        {hasTimeline && (
          <div className="np-timeline">
            <span>{formatDuration(positionMs)}</span>
            <div className="bar">
              <div className="bar-fill np-progress" style={{ width: `${progress}%` }} />
            </div>
            <span>{formatDuration(durationMs)}</span>
          </div>
        )}
      </div>

      <div className="np-controls">
        <button
          className="np-button"
          title="Anterior"
          disabled={!media.canPrevious}
          onClick={() => onControl("previous")}
        >
          <PreviousIcon />
        </button>
        <button
          className="np-button main"
          title={media.isPlaying ? "Pausar" : "Reproducir"}
          disabled={!media.canPlayPause}
          onClick={() => onControl("play-pause")}
        >
          {media.isPlaying ? <PauseIcon /> : <PlayIcon />}
        </button>
        <button className="np-button" title="Siguiente" disabled={!media.canNext} onClick={() => onControl("next")}>
          <NextIcon />
        </button>
      </div>
    </section>
  );
}

// Íconos en SVG dibujados a mano (como el resto de los gráficos de la app)
function PlayIcon() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path d="M8 5.5v13a1 1 0 0 0 1.5.86l10.5-6.5a1 1 0 0 0 0-1.72L9.5 4.64A1 1 0 0 0 8 5.5z" />
    </svg>
  );
}

function PauseIcon() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <rect x="6" y="5" width="4" height="14" rx="1.2" />
      <rect x="14" y="5" width="4" height="14" rx="1.2" />
    </svg>
  );
}

function NextIcon() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path d="M5 6.2v11.6a.8.8 0 0 0 1.2.7l8.6-5.8a.8.8 0 0 0 0-1.4L6.2 5.5a.8.8 0 0 0-1.2.7z" />
      <rect x="16.5" y="5" width="2.6" height="14" rx="1" />
    </svg>
  );
}

function PreviousIcon() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true" style={{ transform: "scaleX(-1)" }}>
      <path d="M5 6.2v11.6a.8.8 0 0 0 1.2.7l8.6-5.8a.8.8 0 0 0 0-1.4L6.2 5.5a.8.8 0 0 0-1.2.7z" />
      <rect x="16.5" y="5" width="2.6" height="14" rx="1" />
    </svg>
  );
}
