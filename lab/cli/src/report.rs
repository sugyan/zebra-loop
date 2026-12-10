//! `lab report`: Markdown tables from the rows of `lab study`.

use std::fmt::Write as _;

use lab_variants::{ClueStats, Tier};

use crate::study::Row;

/// The median of a list; of an even number of values, the mean of the two in
/// the middle. `None` for an empty list.
fn median(values: &mut [f64]) -> Option<f64> {
    values.sort_by(f64::total_cmp);
    match values.len() {
        0 => None,
        len if len % 2 == 1 => Some(values[len / 2]),
        len => Some((values[len / 2 - 1] + values[len / 2]) / 2.0),
    }
}

/// The smallest value with at least `percent` percent of the list at or below
/// it.
fn percentile(values: &mut [f64], percent: usize) -> Option<f64> {
    values.sort_by(f64::total_cmp);
    let rank = (values.len() * percent).div_ceil(100).max(1);
    values.get(rank - 1).copied()
}

/// A number without a needless fraction: `7`, `7.5`.
fn plain(value: f64) -> String {
    if (value - value.round()).abs() < 0.05 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    }
}

fn show(value: Option<f64>) -> String {
    value.map_or_else(|| "–".into(), plain)
}

fn percent(part: usize, whole: usize) -> String {
    if whole == 0 {
        "–".into()
    } else {
        format!("{:.0}%", 100.0 * part as f64 / whole as f64)
    }
}

fn median_of(rows: &[&Row], value: impl Fn(&Row) -> f64) -> Option<f64> {
    median(&mut rows.iter().map(|r| value(r)).collect::<Vec<_>>())
}

/// Reads the number of clues of one kind.
type Kind = fn(&ClueStats) -> usize;

/// The clue kinds with a median above zero, as in "3 walls, 13 numbers".
fn clue_mix(rows: &[&Row]) -> String {
    let kinds: [(&str, Kind); 8] = [
        ("walls", |c| c.walls),
        ("numbers", |c| c.n_posts()),
        ("one-way crossed", |c| c.one_way_live),
        ("one-way uncrossed", |c| c.one_way_dead),
        ("arrows", |c| c.arrows),
        ("line counts", |c| c.line_counts),
        ("lakes", |c| c.lakes),
        ("lake cells", |c| c.lake_cells),
    ];
    let parts: Vec<String> = kinds
        .iter()
        .filter_map(|(name, count)| {
            let m = median_of(rows, |r| count(&r.clues) as f64)?;
            (m > 0.0).then(|| format!("{} {name}", plain(m)))
        })
        .collect();
    if parts.is_empty() {
        "–".into()
    } else {
        parts.join(", ")
    }
}

/// The agnostic tiers of the rows, as in "D1 12, D2 28"; tiers without a row
/// are left out.
fn depth_tiers(rows: &[&Row]) -> String {
    let parts: Vec<String> = ["P", "D1", "D2", "D4", "DINF", "XX"]
        .iter()
        .filter_map(|&name| {
            let count = rows.iter().filter(|r| r.depth_tier == name).count();
            (count > 0).then(|| format!("{name} {count}"))
        })
        .collect();
    parts.join(", ")
}

fn table(out: &mut String, head: &[&str], body: &[Vec<String>]) {
    let _ = writeln!(out, "| {} |", head.join(" | "));
    let rule: Vec<&str> = head
        .iter()
        .enumerate()
        .map(|(i, _)| if i == 0 { "---" } else { "---:" })
        .collect();
    let _ = writeln!(out, "| {} |", rule.join(" | "));
    for line in body {
        let _ = writeln!(out, "| {} |", line.join(" | "));
    }
    out.push('\n');
}

/// "8×8" or "8×8, 2 blocked cells".
fn cell_name(n: usize, holes: usize) -> String {
    match holes {
        0 => format!("{n}×{n}"),
        k => format!("{n}×{n}, {k} blocked cells"),
    }
}

/// The configurations of the rows in order of first appearance.
fn configs_of<'a>(rows: &[&'a Row]) -> Vec<&'a str> {
    let mut configs: Vec<&str> = Vec::new();
    for row in rows {
        if !configs.contains(&row.config.as_str()) {
            configs.push(&row.config);
        }
    }
    configs
}

/// The boards of the rows, ascending.
fn boards_of(rows: &[&Row]) -> Vec<u64> {
    let mut boards: Vec<u64> = rows.iter().map(|r| r.board).collect();
    boards.sort_unstable();
    boards.dedup();
    boards
}

/// How many of the boards give a puzzle of exactly each of the tiers easy,
/// medium and hard with one configuration; `None` if the configuration does
/// not aim at all three.
fn three_tiers(rows: &[&Row], config: &str) -> Option<usize> {
    let three: Vec<&str> = Tier::ALL[..3].iter().map(|t| t.id()).collect();
    let reached = |board: u64, target: &str| {
        rows.iter()
            .any(|r| r.board == board && r.config == config && r.target == target && r.exact)
    };
    let aims = |target: &str| {
        rows.iter()
            .any(|r| r.config == config && r.target == target)
    };
    three.iter().all(|&target| aims(target)).then(|| {
        boards_of(rows)
            .into_iter()
            .filter(|&board| three.iter().all(|&target| reached(board, target)))
            .count()
    })
}

/// The tables over all board sizes.
fn summary(out: &mut String, cells: &[(usize, usize)], rows: &[Row]) {
    let all: Vec<&Row> = rows.iter().collect();
    let groups: Vec<Vec<&Row>> = cells
        .iter()
        .map(|&(n, holes)| {
            rows.iter()
                .filter(|r| r.n == n && r.holes == holes)
                .collect()
        })
        .collect();
    let names: Vec<String> = cells
        .iter()
        .map(|&(n, holes)| cell_name(n, holes))
        .collect();
    let mut head = vec!["variant"];
    head.extend(names.iter().map(String::as_str));

    let _ = writeln!(out, "## Summary\n");
    let _ = writeln!(
        out,
        "Share of the boards that give a puzzle of exactly each of the tiers easy, medium and hard:\n"
    );
    let mut body = vec![
        std::iter::once("boards".to_string())
            .chain(groups.iter().map(|g| boards_of(g).len().to_string()))
            .collect::<Vec<_>>(),
    ];
    for config in configs_of(&all) {
        let shares: Vec<Option<String>> = groups
            .iter()
            .map(|g| three_tiers(g, config).map(|three| percent(three, boards_of(g).len())))
            .collect();
        if shares.iter().all(Option::is_none) {
            continue;
        }
        let mut line = vec![config.to_string()];
        line.extend(shares.into_iter().map(|s| s.unwrap_or_else(|| "–".into())));
        body.push(line);
    }
    table(out, &head, &body);

    let _ = writeln!(
        out,
        "Time to make one hard puzzle in milliseconds, all attempts together: median and slowest.\n"
    );
    let hard = Tier::Hard.id();
    let mut body = Vec::new();
    for config in configs_of(&all) {
        let times: Vec<Option<String>> = groups
            .iter()
            .map(|g| {
                let mut times: Vec<f64> = g
                    .iter()
                    .filter(|r| r.config == config && r.target == hard)
                    .map(|r| r.millis)
                    .collect();
                let middle = median(&mut times)?;
                let slowest = times.last().copied()?;
                Some(format!("{middle:.1} / {slowest:.1}"))
            })
            .collect();
        if times.iter().all(Option::is_none) {
            continue;
        }
        let mut line = vec![config.to_string()];
        line.extend(times.into_iter().map(|t| t.unwrap_or_else(|| "–".into())));
        body.push(line);
    }
    table(out, &head, &body);
}

/// The tables for one board size and number of blocked cells.
fn section(out: &mut String, n: usize, holes: usize, rows: &[&Row]) {
    let configs = configs_of(rows);
    let boards = boards_of(rows);
    let tiers: Vec<&str> = Tier::ALL.iter().map(|t| t.id()).collect();
    let of = |config: &str, target: &str| -> Vec<&Row> {
        rows.iter()
            .copied()
            .filter(|r| r.config == config && r.target == target)
            .collect()
    };
    let exact_of = |config: &str, target: &str| -> Vec<&Row> {
        of(config, target).into_iter().filter(|r| r.exact).collect()
    };

    let _ = writeln!(out, "## {}\n", cell_name(n, holes));
    let not_unique = rows.iter().filter(|r| !r.unique).count();
    let _ = writeln!(
        out,
        "{} boards, {} puzzles; {} of them without a unique solution.\n",
        boards.len(),
        rows.len(),
        not_unique
    );

    // Which tiers can be made.
    let _ = writeln!(
        out,
        "Share of the boards that give a puzzle of exactly the wanted tier, and of the boards that give all of easy, medium and hard:\n"
    );
    let mut body = Vec::new();
    for &config in &configs {
        let mut line = vec![config.to_string()];
        for &target in &tiers {
            let all = of(config, target);
            line.push(percent(all.iter().filter(|r| r.exact).count(), all.len()));
        }
        line.push(
            three_tiers(rows, config)
                .map_or_else(|| "–".into(), |three| percent(three, boards.len())),
        );
        body.push(line);
    }
    let mut head = vec!["variant"];
    head.extend(&tiers);
    head.push("easy to hard");
    table(out, &head, &body);

    // What the puzzles look like and what they ask for.
    let _ = writeln!(
        out,
        "The puzzles of exactly the wanted tier (medians). *giveaways*: clues other than walls and arrows that settle a side all by themselves. *first pass*: share of the undecided sides that the first propagation settles, with the rules of the easy tier and with all rules. *what-ifs*: single assumptions that have to be refuted after that, with all rules; *deep* ones need more than one round. *depth*: the puzzles by the deepest what-if they need.\n"
    );
    let mut body = Vec::new();
    for &config in &configs {
        for &target in &tiers {
            let exact = exact_of(config, target);
            if exact.is_empty() {
                continue;
            }
            let share = |decided: fn(&Row) -> usize| {
                median_of(&exact, |r| {
                    if r.open_sides == 0 {
                        100.0
                    } else {
                        100.0 * decided(r) as f64 / r.open_sides as f64
                    }
                })
                .map_or_else(|| "–".into(), |m| format!("{m:.0}%"))
            };
            body.push(vec![
                config.to_string(),
                target.to_string(),
                exact.len().to_string(),
                show(median_of(&exact, |r| r.clues.total as f64)),
                clue_mix(&exact),
                show(median_of(&exact, |r| r.giveaways as f64)),
                share(|r| r.first_pass_easy),
                share(|r| r.first_pass_all),
                show(median_of(&exact, |r| {
                    f64::from(r.what_ifs.iter().sum::<u32>())
                })),
                show(median_of(&exact, |r| {
                    f64::from(r.what_ifs[1..].iter().sum::<u32>())
                })),
                depth_tiers(&exact),
            ]);
        }
    }
    table(
        out,
        &[
            "variant",
            "tier",
            "puzzles",
            "clues",
            "of which",
            "giveaways",
            "first pass (easy rules)",
            "first pass (all rules)",
            "what-ifs",
            "deep",
            "depth",
        ],
        &body,
    );

    // One-way marks that the loop crosses.
    let with_marks: Vec<(&str, &str, Vec<&Row>)> = configs
        .iter()
        .flat_map(|&config| tiers.iter().map(move |&target| (config, target)))
        .map(|(config, target)| {
            let marked: Vec<&Row> = exact_of(config, target)
                .into_iter()
                .filter(|r| r.clues.n_one_way() > 0)
                .collect();
            (config, target, marked)
        })
        .filter(|(_, _, marked)| !marked.is_empty())
        .collect();
    if !with_marks.is_empty() {
        let _ = writeln!(
            out,
            "One-way sides: the share of them that the loop crosses (median), and the puzzles in which it crosses none, so that every one-way side could as well be a wall:\n"
        );
        let body: Vec<Vec<String>> = with_marks
            .iter()
            .map(|(config, target, marked)| {
                let crossed = median_of(marked, |r| {
                    100.0 * r.clues.one_way_live as f64 / r.clues.n_one_way() as f64
                });
                let none = marked.iter().filter(|r| r.clues.one_way_live == 0).count();
                vec![
                    config.to_string(),
                    target.to_string(),
                    marked.len().to_string(),
                    crossed.map_or_else(|| "–".into(), |m| format!("{m:.0}%")),
                    percent(none, marked.len()),
                ]
            })
            .collect();
        table(
            out,
            &["variant", "tier", "puzzles", "crossed", "none crossed"],
            &body,
        );
    }

    // Time.
    let _ = writeln!(
        out,
        "Time to make one puzzle in milliseconds, all attempts together, whether or not the tier was reached:\n"
    );
    let mut body = Vec::new();
    for &config in &configs {
        for &target in &tiers {
            let all = of(config, target);
            if all.is_empty() {
                continue;
            }
            let mut times: Vec<f64> = all.iter().map(|r| r.millis).collect();
            let attempts =
                all.iter().map(|r| f64::from(r.attempts)).sum::<f64>() / all.len() as f64;
            body.push(vec![
                config.to_string(),
                target.to_string(),
                format!("{:.1}", median(&mut times).unwrap_or(0.0)),
                format!("{:.1}", percentile(&mut times, 90).unwrap_or(0.0)),
                format!("{:.1}", times.last().copied().unwrap_or(0.0)),
                format!("{attempts:.2}"),
            ]);
        }
    }
    table(
        out,
        &["variant", "tier", "median", "90%", "slowest", "attempts"],
        &body,
    );
}

/// The report for the rows of one or more runs of `lab study`: a summary over
/// all board sizes, then one section per board size and number of blocked
/// cells, in ascending order.
pub fn report(rows: &[Row]) -> String {
    let mut cells: Vec<(usize, usize)> = rows.iter().map(|r| (r.n, r.holes)).collect();
    cells.sort_unstable();
    cells.dedup();
    let mut out = String::new();
    if !cells.is_empty() {
        summary(&mut out, &cells, rows);
    }
    for (n, holes) in cells {
        let group: Vec<&Row> = rows
            .iter()
            .filter(|r| r.n == n && r.holes == holes)
            .collect();
        section(&mut out, n, holes, &group);
    }
    out
}

/// Reads rows written by `lab study`, one JSON object per line.
pub fn parse_rows(text: &str) -> Result<Vec<Row>, String> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(number, line)| {
            serde_json::from_str(line).map_err(|e| format!("line {}: {e}", number + 1))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::study::{Plan, configs, run};
    use lab_variants::VariantId;

    #[test]
    fn medians_and_percentiles() {
        assert_eq!(median(&mut []), None);
        assert_eq!(median(&mut [3.0]), Some(3.0));
        assert_eq!(median(&mut [4.0, 1.0, 3.0]), Some(3.0));
        assert_eq!(median(&mut [4.0, 1.0, 3.0, 2.0]), Some(2.5));
        assert_eq!(percentile(&mut [], 90), None);
        let mut ten: Vec<f64> = (1..=10).map(f64::from).collect();
        assert_eq!(percentile(&mut ten, 90), Some(9.0));
        assert_eq!(percentile(&mut ten, 100), Some(10.0));
        assert_eq!(percentile(&mut ten, 1), Some(1.0));
        assert_eq!(percentile(&mut [5.0], 90), Some(5.0));
        assert_eq!(plain(7.0), "7");
        assert_eq!(plain(7.5), "7.5");
        assert_eq!(percent(1, 3), "33%");
        assert_eq!(percent(0, 0), "–");
    }

    #[test]
    fn a_report_has_one_section_per_size_and_counts_what_the_rows_say() {
        let plan = Plan {
            seed: 4,
            cells: vec![(6, 2), (6, 0)],
            boards: 4,
            attempts: 2,
            threads: 2,
        };
        let rows = run(&plan, &configs(&VariantId::ALL, &Tier::ALL), &|_, _| {});
        let lines: String = rows
            .iter()
            .map(|row| serde_json::to_string(row).expect("a row") + "\n")
            .collect();
        let parsed = parse_rows(&lines).expect("rows");
        assert_eq!(parsed, rows);
        let text = report(&parsed);
        // The sections come in ascending order whatever the order of the rows.
        let open = text.find("## 6×6\n").expect("the open boards");
        let blocked = text
            .find("## 6×6, 2 blocked cells\n")
            .expect("the blocked boards");
        assert!(open < blocked);
        assert_eq!(
            text.matches("4 boards, 104 puzzles; 0 of them without")
                .count(),
            2
        );
        // Every easy puzzle is exact, so the first table says 100% for walls.
        assert!(text.contains("| walls | 100% |"), "{text}");
        // The one-way tutorial is measured at the easy tier only.
        let tutorial = text
            .lines()
            .find(|l| l.starts_with("| oneway-tutorial | 100% |"))
            .expect("the tutorial line");
        assert_eq!(tutorial, "| oneway-tutorial | 100% | – | – | – | – | – |");
        // The summary comes first, with one column per section and without the
        // configuration that aims at one tier only.
        assert!(text.starts_with("## Summary\n"), "{text}");
        assert!(
            text.contains("| variant | 6×6 | 6×6, 2 blocked cells |\n"),
            "{text}"
        );
        assert!(text.contains("| boards | 4 | 4 |\n"), "{text}");
        let top = &text[..open];
        assert!(top.contains("\n| walls | "), "{top}");
        assert!(!top.contains("oneway-tutorial"), "{top}");
        assert!(parse_rows("{}\n").is_err());
        assert_eq!(parse_rows("\n\n").expect("no rows"), []);
        assert_eq!(report(&[]), "");
    }
}
