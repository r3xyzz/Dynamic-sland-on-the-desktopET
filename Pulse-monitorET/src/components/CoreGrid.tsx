interface CoreGridProps {
  cores: number[];
}

export function CoreGrid({ cores }: CoreGridProps) {
  return (
    <div className="core-grid">
      {cores.map((usage, i) => (
        <div key={i} className="core" title={`Hilo ${i}: ${usage.toFixed(0)}%`}>
          <div className="core-bar">
            <div className="core-fill" style={{ height: `${usage}%` }} />
          </div>
          <span>{i}</span>
        </div>
      ))}
    </div>
  );
}

// Qué hace: una barra vertical por cada uno de tus 16 hilos. La altura del relleno es directamente el % de uso. title muestra un tooltip al pasar el mouse. key es obligatorio en listas de React para que sepa qué elemento actualizar.
// What it does: a vertical bar for each of your 16 threads. The height of the fill is directly proportional to the usage percentage. `title` displays a tooltip when you hover over it. `key` is required in React lists so it knows which element to update.
