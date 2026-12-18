const UNITS = ["B", "KB", "MB", "GB", "TB"];

/** 1073741824 -> "1.0 GB" */
export function formatBytes(bytes: number, decimals = 1): string {
  if (bytes <= 0) return "0 B";
  const i = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), UNITS.length - 1);
  const value = bytes / 1024 ** i;
  return `${value.toFixed(i === 0 ? 0 : decimals)} ${UNITS[i]}`;
}

/** 12.3456 -> "12.3%" */
export function formatPercent(value: number): string {
  return `${value.toFixed(1)}%`;
}

/** 215000 ms -> "3:35", 3725000 ms -> "1:02:05" */
export function formatDuration(ms: number): string {
  const total = Math.floor(ms / 1000);
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const seconds = String(total % 60).padStart(2, "0");
  return hours > 0 ? `${hours}:${String(minutes).padStart(2, "0")}:${seconds}` : `${minutes}:${seconds}`;
}

/** 164260 -> "1d 21h 37m" */
export function formatUptime(totalSecs: number): string {
  const days = Math.floor(totalSecs / 86400);
  const hours = Math.floor((totalSecs % 86400) / 3600);
  const minutes = Math.floor((totalSecs % 3600) / 60);
  return days > 0 ? `${days}d ${hours}h ${minutes}m` : `${hours}h ${minutes}m`;
}

// Qué hace: convierte números crudos en texto legible. El truco de formatBytes es que log(bytes) / log(1024) calcula cuántas veces cabe 1024 en el número: 0 son bytes, 1 son KB, 2 son MB, etc. Así se elige la unidad automáticamente. Son funciones "puras" (mismo dato de entrada, mismo resultado), así que son fáciles de testear más adelante.
// What it does: converts raw numbers into readable text. The trick with `formatBytes` is that `log(bytes) / log(1024)` calculates how many times 1024 fits into the number: 0 means bytes, 1 means KB, 2 means MB, and so on. This automatically selects the unit. These are “pure” functions (same input data, same result), so they’re easy to test later on.
