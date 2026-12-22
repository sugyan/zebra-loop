import { useState } from "react";
import { BoardView } from "zebra-loop-player";
import { black8, easy8, tutorial6 } from "zebra-loop-player/fixtures";
import "zebra-loop-player/styles.css";

const PUZZLES = [
  { name: "6×6, first steps", ...tutorial6 },
  { name: "8×8, easy", ...easy8 },
  { name: "8×8, two black cells", ...black8 },
];

/**
 * A stand-in until there is an engine that generates puzzles: it shows three
 * fixed ones, so that the drawing of the board can be looked at.
 */
function App() {
  const [chosen, setChosen] = useState(0);
  const [showSolution, setShowSolution] = useState(false);
  const { puzzle, solution } = PUZZLES[chosen];

  return (
    <main className="mx-auto flex max-w-2xl flex-col items-center gap-4 p-4">
      <h1 className="text-2xl font-bold">Zebra Loop</h1>
      <div className="flex flex-wrap items-center justify-center gap-x-5 gap-y-2">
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
        <label className="flex items-center gap-2">
          <input
            type="checkbox"
            checked={showSolution}
            onChange={(e) => setShowSolution(e.target.checked)}
          />
          Show solution
        </label>
      </div>
      <BoardView puzzle={puzzle} loop={showSolution ? solution : undefined} />
    </main>
  );
}

export default App;
