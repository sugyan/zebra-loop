//! Counts, indices and draws that must never change, from `data/pinned.txt`.

mod common;

use std::str::FromStr;

use common::{drawn, field_with};
use zebra_loop_core::{CellId, Rng64, Solution};
use zebra_loop_sampler::{
    LoopTable, ScanStats, count_loops_with_stats, sample_black, sample_solution,
};

const PINNED: &str = include_str!("data/pinned.txt");

/// One record of the file: its lines, taken one after the other.
struct Record<'a> {
    lines: std::iter::Peekable<std::vec::IntoIter<(&'a str, &'a str)>>,
}

impl<'a> Record<'a> {
    /// The values of the next line if it starts with `word`.
    fn next_if(&mut self, word: &str) -> Option<&'a str> {
        self.lines
            .next_if(|&(first, _)| first == word)
            .map(|(_, values)| values)
    }

    /// The values of the next line, which has to start with `word`.
    fn text(&mut self, word: &str) -> &'a str {
        self.next_if(word)
            .unwrap_or_else(|| panic!("no {word} but {:?}", self.lines.peek()))
    }

    fn numbers(&mut self, word: &str) -> Vec<usize> {
        self.text(word).split_whitespace().map(number).collect()
    }

    fn number<T: FromStr>(&mut self, word: &str) -> T {
        number(self.text(word))
    }

    /// The generator of the `seed` line.
    fn rng(&mut self) -> Rng64 {
        Rng64::new(self.number("seed"))
    }

    /// Compares the rest of the record, three draws and the state of the
    /// generator after them, with those of `draw`.
    fn check_draws<T: PartialEq + std::fmt::Debug>(
        mut self,
        mut rng: Rng64,
        read: impl Fn(&str) -> T,
        draw: impl Fn(&mut Rng64) -> Option<T>,
    ) {
        for _ in 0..3 {
            let expected = match self.text("draw") {
                "none" => None,
                values => Some(read(values)),
            };
            assert_eq!(draw(&mut rng), expected);
        }
        assert_eq!(rng.next_u64(), self.number::<u64>("next"));
        assert_eq!(self.lines.next(), None);
    }
}

fn number<T: FromStr>(text: &str) -> T {
    text.parse()
        .unwrap_or_else(|_| panic!("{text:?} is no number"))
}

/// The records whose first line starts with `word`.
fn records(word: &str) -> Vec<Record<'static>> {
    let lines: Vec<&str> = PINNED
        .lines()
        .filter(|line| !line.starts_with('#'))
        .collect();
    lines
        .split(|line| line.is_empty())
        .filter(|record| !record.is_empty())
        .map(|record| {
            let lines: Vec<_> = record
                .iter()
                .map(|line| line.split_once(' ').unwrap_or((line, "")))
                .collect();
            Record {
                lines: lines.into_iter().peekable(),
            }
        })
        .filter_map(|mut record| {
            let &(first, _) = record.lines.peek()?;
            (first == word).then_some(record)
        })
        .collect()
}

#[test]
fn counts_indices_and_draws_of_fields() {
    let records = records("field");
    assert_eq!(records.len(), 23);
    for mut record in records {
        let n = record.number("field");
        let mut field = field_with(n, &record.numbers("black"));
        for side in record.numbers("forbidden") {
            field.forbid(side);
        }
        for side in record.numbers("forced") {
            field.force(side);
        }

        let table = LoopTable::new(&field);
        let count: u128 = record.number("count");
        let [layers, peak_states, total_states, kept] = record.numbers("states")[..] else {
            panic!("four numbers of states");
        };
        let stats = ScanStats {
            layers,
            peak_states,
            total_states: total_states as u64,
        };
        assert_eq!(count_loops_with_stats(&field), (count, stats), "{field:?}");
        assert_eq!((table.count(), table.n_states()), (count, kept));

        let mut last = None;
        while let Some(values) = record.next_if("loop") {
            let (index, lp) = values.split_once(' ').expect("an index and a loop");
            let (index, lp) = (number(index), drawn(lp));
            assert_eq!(table.nth(index), lp, "loop {index} of {field:?}");
            assert_eq!(table.rank(&lp), Some(index), "{lp}");
            last = Some(index);
        }
        assert_eq!(last, count.checked_sub(1));

        let rng = record.rng();
        record.check_draws(rng, drawn, |rng| table.sample(rng));
    }
}

#[test]
fn draws_of_black_cells() {
    let records = records("black-cells");
    assert_eq!(records.len(), 37);
    for mut record in records {
        let [n, k] = record.numbers("black-cells")[..] else {
            panic!("a size and a number of black cells");
        };
        let cells =
            |values: &str| -> Vec<CellId> { values.split_whitespace().map(number).collect() };
        let rng = record.rng();
        record.check_draws(rng, cells, |rng| {
            let black = sample_black(n, k, rng)?;
            Some((0..n * n).filter(|&cell| black[cell]).collect())
        });
    }
}

#[test]
fn draws_of_solved_boards() {
    let records = records("solution");
    assert_eq!(records.len(), 14);
    for mut record in records {
        let [n, k] = record.numbers("solution")[..] else {
            panic!("a size and a number of black cells");
        };
        let rng = record.rng();
        record.check_draws(rng, drawn, |rng| -> Option<Solution> {
            sample_solution(n, k, rng)
        });
    }
}
