//! What `tests/data/compact.json` has to be.

use zebra_loop_core::{Puzzle, Rng64};

/// The vectors: the example, the extremes of the smallest and the largest board,
/// and random puzzles of all kinds of sizes.
pub fn vectors() -> String {
    let all = |n: usize, black: bool, walls: bool, count: Option<u8>| {
        let sides = 2 * n * (n - 1);
        Puzzle::new(
            n,
            vec![black; n * n],
            vec![walls; sides],
            vec![count; 2 * (n - 1)],
        )
        .unwrap()
    };
    let mut puzzles = vec![super::example()];
    for n in [2, 16] {
        puzzles.push(all(n, false, false, None));
        puzzles.push(all(n, true, true, Some(n as u8)));
    }
    let mut rng = Rng64::new(6);
    puzzles.extend((2..=16).map(|n| super::random_puzzle(n, &mut rng)));
    let lines: Vec<String> = puzzles
        .iter()
        .map(|puzzle| {
            let compact = serde_json::to_string(&puzzle.to_compact()).unwrap();
            let puzzle = serde_json::to_string(puzzle).unwrap();
            format!(r#"  {{ "compact": {compact}, "puzzle": {puzzle} }}"#)
        })
        .collect();
    format!("[\n{}\n]\n", lines.join(",\n"))
}
