import type { ProcessInfo } from "../types";
import { formatBytes, formatPercent } from "../utils/format";

interface ProcessTableProps {
  processes: ProcessInfo[];
}

export function ProcessTable({ processes }: ProcessTableProps) {
  return (
    <table>
      <thead>
        <tr>
          <th>Proceso</th>
          <th className="num">PID</th>
          <th className="num">CPU</th>
          <th className="num">Memoria</th>
        </tr>
      </thead>
      <tbody>
        {processes.map((p) => (
          <tr key={p.pid}>
            <td>{p.name}</td>
            <td className="num muted">{p.pid}</td>
            <td className="num">{formatPercent(p.cpuUsage)}</td>
            <td className="num">{formatBytes(p.memory)}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

// Qué hace: una tabla simple. Usamos el pid como key porque es único para cada proceso. La clase num alinea los números a la derecha para que se lean mejor.
// What it does: a simple table. We use the PID as the key because it is unique for each process. The `num` class aligns numbers to the right for better readability.