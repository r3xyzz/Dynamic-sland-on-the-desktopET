import { HISTORY_SIZE } from "../hooks/useSystemMonitor";

interface SparklineProps {
  data: number[];
  /** Valor máximo del eje Y. Si no se da, se usa el mayor de los datos. */
  max?: number;
  color?: string;
}

const WIDTH = 200;
const HEIGHT = 48;

export function Sparkline({ data, max, color = "var(--accent)" }: SparklineProps) {
  const top = max ?? Math.max(...data, 1);
  const step = WIDTH / (HISTORY_SIZE - 1);

  // Cada valor se convierte en un punto (x, y). Los más nuevos quedan a la derecha.
  const points = data.map((value, i) => {
    const x = WIDTH - (data.length - 1 - i) * step;
    const y = HEIGHT - (Math.min(value, top) / top) * (HEIGHT - 2) - 1;
    return `${x.toFixed(1)},${y.toFixed(1)}`;
  });

  const line = points.join(" ");
  const firstX = points[0]?.split(",")[0] ?? WIDTH;
  const area = `${firstX},${HEIGHT} ${line} ${WIDTH},${HEIGHT}`;

  return (
    <svg className="sparkline" viewBox={`0 0 ${WIDTH} ${HEIGHT}`} preserveAspectRatio="none">
      {data.length > 1 && (
        <>
          <polygon points={area} fill={color} opacity={0.15} />
          <polyline points={line} fill="none" stroke={color} strokeWidth={2} vectorEffect="non-scaling-stroke" />
        </>
      )}
    </svg>
  );
}

// Qué hace: dibuja el mini gráfico de línea con SVG puro.
// El SVG mide 200×48 "unidades", y preserveAspectRatio="none" lo estira al ancho de la tarjeta.
// X: el valor más nuevo queda en el borde derecho y los anteriores se van corriendo a la izquierda. Así el gráfico "avanza".
// Y: en SVG el 0 está arriba, por eso calculamos HEIGHT - ...: un valor alto queda cerca del techo.
// polyline es la línea y polygon es el relleno suave de abajo (la misma línea, cerrada contra el piso).
// Para la red no le pasamos max, así que se autoescala al valor más alto. CPU y RAM usan max={100} porque son porcentajes.

// What it does: draws the mini line chart using pure SVG.
// The SVG measures 200×48 "units," and preserveAspectRatio="none" stretches it to the width of the card.
// X-axis: the newest value is positioned at the right edge, while previous values ​​shift to the left—making the chart appear to "advance."
// Y-axis: in SVG, 0 is at the top, which is why we calculate HEIGHT - ...; a higher value appears closer to the top.
// The polyline represents the line itself, while the polygon provides the soft fill underneath (the same line, closed against the bottom).
// For network data, we don't provide a 'max' value, so it auto-scales based on the highest value. CPU and RAM use max={100} because they represent percentages.