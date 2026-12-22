import { useState } from "react";
import { Player, type ZebraLoopEngine } from "zebra-loop-player";
import { black8, easy8, medium10, tutorial6 } from "zebra-loop-player/fixtures";
import "zebra-loop-player/styles.css";

const PUZZLES = [
  { name: "6×6, first steps", ...tutorial6 },
  { name: "8×8, easy", ...easy8 },
  { name: "8×8, two black cells", ...black8 },
  { name: "10×10, medium", ...medium10 },
];

/** Stands in for the engine that will generate puzzles and give hints. */
const engine: ZebraLoopEngine = {
  generatePuzzle: () => Promise.reject(new Error("There is no generator yet")),
  requestHint: () => Promise.resolve(null),
  randomSeed: () => 0n,
};

/**
 * A stand-in until there is an engine that generates puzzles: it lets one play
 * a few fixed ones.
 */
function App() {
  const [chosen, setChosen] = useState(0);
  const { puzzle, solution } = PUZZLES[chosen];

  return (
    <main className="mx-auto flex max-w-2xl flex-col items-center gap-2 px-2 py-2">
      <label className="flex items-center gap-2">
        Puzzle
        <select
          className="rounded-lg border border-gray-300 bg-white px-2 py-1"
          value={chosen}
          onChange={(e) => setChosen(Number(e.target.value))}
        >
          {PUZZLES.map(({ name }, i) => (
            <option key={name} value={i}>
              {name}
            </option>
          ))}
        </select>
      </label>
      <Player puzzle={puzzle} solution={solution} engine={engine} />
    </main>
  );
}

export default App;
