import type { Level } from "../utils/levels";

interface MiniRingProps {
  /** 0 a 100 */
  percent: number;
  /** Color normal. Si el nivel es warn o danger, el CSS lo cambia a amarillo o rojo. */
  color: string;
  level: Level;
  size?: number;
}

/** Anillo de progreso pequeño, como los de la isla dinámica del iPhone. */
export function MiniRing({ percent, color, level, size = 18 }: MiniRingProps) {
  const stroke = 3;
  const radius = (size - stroke) / 2;
  const circumference = 2 * Math.PI * radius;
  const clamped = Math.min(Math.max(percent, 0), 100);
  const center = size / 2;

  return (
    <svg className={`mini-ring ${level}`} width={size} height={size} viewBox={`0 0 ${size} ${size}`}>
      <circle className="mini-ring-track" cx={center} cy={center} r={radius} strokeWidth={stroke} fill="none" />
      <circle
        className="mini-ring-fill"
        cx={center}
        cy={center}
        r={radius}
        stroke={color}
        strokeWidth={stroke}
        fill="none"
        strokeLinecap="round"
        // Truco: un trazo "punteado" con un solo guion del largo del círculo.
        // Moviendo el offset se muestra solo una parte = el porcentaje.
        strokeDasharray={circumference}
        strokeDashoffset={circumference * (1 - clamped / 100)}
        // Empezar arriba (las 12 en punto) en vez de a la derecha
        transform={`rotate(-90 ${center} ${center})`}
      />
    </svg>
  );
}
