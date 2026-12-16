import "./App.css";
import { Island } from "./components/island/Island";

function App() {
  return <Island />;
}

export default App;

// (Nota: la pantalla ahora la arma components/island/Island.tsx. Los "early returns"
//  de abajo siguen la misma idea, pero ahora están en Island.tsx.)
// Qué hace: arma la pantalla. Fíjate en los "early returns": si hay error, muestra el error; si los datos aún no llegan, muestra "Cargando…". Después de esos dos if, TypeScript sabe que info y snapshot ya no son null, así que puedes usarlos sin ?..
// What it does: builds the screen. Notice the “early returns”: if there’s an error, it shows the error; if the data hasn’t arrived yet, it shows “Loading…”. After those two `if` statements, TypeScript knows that `info` and `snapshot` are no longer null, so you can use them without `?`.