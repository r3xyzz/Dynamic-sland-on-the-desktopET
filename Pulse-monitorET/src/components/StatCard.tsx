import type { ReactNode } from "react";

interface StatCardProps {
  title: string;
  value: string;
  subtitle?: string;
  /** Algo pequeño a la derecha del título, ej: la temperatura de la GPU */
  badge?: ReactNode;
  children?: ReactNode;
}

export function StatCard({ title, value, subtitle, badge, children }: StatCardProps) {
  return (
    <section className="card">
      <header className="card-title">
        {title}
        {badge}
      </header>
      <div className="card-value">{value}</div>
      {subtitle && <div className="card-subtitle">{subtitle}</div>}
      {children}
    </section>
  );
}

// Qué hace: una tarjeta genérica que reutilizamos 3 veces (CPU, Memoria y Red). children es lo que pongas entre <StatCard> y </StatCard>; aquí será el gráfico. subtitle? con ? significa opcional, y {subtitle && ...} solo lo dibuja si existe.
// What it does: a generic card that we reuse 3 times (CPU, Memory, and Network). `children` is whatever you put between `<StatCard>` and `</StatCard>`; here, it will be the chart. `subtitle?`—the question mark means it's optional, and `{subtitle && ...}` only renders it if it exists.
