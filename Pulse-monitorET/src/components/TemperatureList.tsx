import type { TemperatureReading } from "../types";

interface TemperatureListProps {
  temperatures: TemperatureReading[];
}

const KIND_LABEL: Record<TemperatureReading["kind"], string> = {
  gpu: "GPU",
};

/** Si no conocemos el límite del componente, usamos 100 °C como referencia. */
const DEFAULT_LIMIT = 100;

/** Color según qué tan cerca está del límite: verde, amarillo o rojo. */
function levelFor(celsius: number, limit: number): "ok" | "warn" | "danger" {
  const ratio = celsius / limit;
  if (ratio >= 0.9) return "danger";
  if (ratio >= 0.75) return "warn";
  return "ok";
}

export function TemperatureList({ temperatures }: TemperatureListProps) {
  if (temperatures.length === 0) {
    return <p className="muted">No se encontró una GPU NVIDIA.</p>;
  }

  return (
    <div>
      {temperatures.map((t) => {
        const limit = t.critical ?? DEFAULT_LIMIT;
        const level = levelFor(t.celsius, limit);
        const percent = Math.min((t.celsius / limit) * 100, 100);

        return (
          <div key={t.label} className="temp">
            <div className="temp-header">
              <span>
                <span className="tag">{KIND_LABEL[t.kind]}</span>
                {t.label}
              </span>
              <span className={`temp-value ${level}`}>{t.celsius.toFixed(0)} °C</span>
            </div>
            <div className="bar">
              <div className={`bar-fill ${level}`} style={{ width: `${percent}%` }} />
            </div>
            {t.critical !== null && (
              <div className="temp-limit muted">Límite: {t.critical.toFixed(0)} °C</div>
            )}
          </div>
        );
      })}
    </div>
  );
}
