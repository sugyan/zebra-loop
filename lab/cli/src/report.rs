//! `lab report`: Markdown tables from the rows of `lab study`.

use std::collections::HashSet;
use std::fmt::Write as _;

use lab_rate::{LADDER, Technique};
use lab_variants::ClueStats;

use crate::study::{RUNGS, Row, Scale};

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

/// A share in whole percent, or a dash for a share of nothing. An exact half
/// goes to the even neighbour, as it does wherever a number is printed with
/// fewer digits than it has: 1 of 200 is 0%, 3 of 200 and 5 of 200 are 2%.
fn percent(part: usize, whole: usize) -> String {
    if whole == 0 {
        "–".into()
    } else {
        format!("{:.0}%", 100.0 * part as f64 / whole as f64)
    }
}

/// A share of the boards of a table. The table gives the number of its
/// boards once, so a share of fewer boards names its whole, as in
/// "50% of 4": the rows of two runs may cover different boards.
fn share(part: usize, whole: usize, boards: usize) -> String {
    let share = percent(part, whole);
    if whole == 0 || whole == boards {
        share
    } else {
        format!("{share} of {whole}")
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

/// The share of the boards that give a puzzle of exactly each of the first
/// three tiers of the scale with one configuration, as its part and its
/// whole. The whole is the boards on which the configuration was measured at
/// all three tiers, which need not be every board of the rows: the rows of
/// two runs may cover different boards. `None` if there is no such board.
fn three_tiers(scale: Scale, rows: &[&Row], config: &str) -> Option<(usize, usize)> {
    let three = &scale.tiers()[..3];
    let mine: Vec<&Row> = rows
        .iter()
        .copied()
        .filter(|r| r.config == config)
        .collect();
    let made =
        |board: u64, target: &str| mine.iter().find(|r| r.board == board && r.target == target);
    let measured: Vec<u64> = boards_of(&mine)
        .into_iter()
        .filter(|&board| three.iter().all(|&target| made(board, target).is_some()))
        .collect();
    let reached = measured
        .iter()
        .filter(|&&board| {
            three
                .iter()
                .all(|&target| made(board, target).is_some_and(|r| r.exact))
        })
        .count();
    (!measured.is_empty()).then_some((reached, measured.len()))
}

/// "easy, medium and hard".
fn first_three(scale: Scale) -> String {
    let tiers = scale.tiers();
    format!("{}, {} and {}", tiers[0], tiers[1], tiers[2])
}

/// The tables over all board sizes. A table without a line is left out, and
/// so is the whole summary if that leaves nothing: rows of a study of the
/// first tier alone have neither three tiers nor a third one.
fn summary(out: &mut String, scale: Scale, cells: &[(usize, usize)], all: &[&Row]) {
    let groups: Vec<Vec<&Row>> = cells
        .iter()
        .map(|&(n, holes)| {
            all.iter()
                .copied()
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
    // One line per configuration with something to say in any of the groups.
    let lines = |entry: &dyn Fn(&[&Row], &str) -> Option<String>| -> Vec<Vec<String>> {
        configs_of(all)
            .into_iter()
            .filter_map(|config| {
                let entries: Vec<Option<String>> =
                    groups.iter().map(|g| entry(g, config)).collect();
                entries.iter().any(Option::is_some).then(|| {
                    std::iter::once(config.to_string())
                        .chain(entries.into_iter().map(|e| e.unwrap_or_else(|| "–".into())))
                        .collect()
                })
            })
            .collect()
    };

    let third = scale.tiers()[2];
    let shares = lines(&|group, config| {
        three_tiers(scale, group, config)
            .map(|(part, whole)| share(part, whole, boards_of(group).len()))
    });
    let times = lines(&|group, config| {
        let mut times: Vec<f64> = group
            .iter()
            .filter(|r| r.config == config && r.target == third)
            .map(|r| r.millis)
            .collect();
        let middle = median(&mut times)?;
        let slowest = times.last().copied()?;
        Some(format!("{middle:.1} / {slowest:.1}"))
    });
    if shares.is_empty() && times.is_empty() {
        return;
    }
    let _ = writeln!(out, "## Summary\n");
    if !shares.is_empty() {
        let _ = writeln!(
            out,
            "Share of the boards that give a puzzle of exactly each of the tiers {}:\n",
            first_three(scale)
        );
        let mut body = vec![
            std::iter::once("boards".to_string())
                .chain(groups.iter().map(|g| boards_of(g).len().to_string()))
                .collect::<Vec<_>>(),
        ];
        body.extend(shares);
        table(out, &head, &body);
    }
    if !times.is_empty() {
        let _ = writeln!(
            out,
            "Time to make one {third} puzzle in milliseconds, all attempts together: median and slowest.\n"
        );
        table(out, &head, &times);
    }
}

/// The techniques after the four basic ones, in ladder order. Following the
/// flow is one of them, although it belongs to the basic rung.
fn beyond_basic() -> impl Iterator<Item = Technique> {
    LADDER
        .iter()
        .filter(|entry| entry.tier != lab_rate::Tier::Basic)
        .map(|entry| entry.technique)
}

/// The lowest rungs that solve the puzzles, as in "basic 3, regions 12";
/// "none" counts the puzzles that no rung solves.
fn rungs_of(rows: &[&Row]) -> String {
    let count = |rung: Option<usize>| {
        rows.iter()
            .filter(|r| r.named.as_ref().is_some_and(|named| named.rung() == rung))
            .count()
    };
    let mut parts: Vec<String> = RUNGS
        .iter()
        .enumerate()
        .filter_map(|(i, rung)| {
            let puzzles = count(Some(i));
            (puzzles > 0).then(|| format!("{} {puzzles}", rung.id))
        })
        .collect();
    let none = count(None);
    if none > 0 {
        parts.push(format!("none {none}"));
    }
    parts.join(", ")
}

/// The tables for one board size and number of blocked cells.
fn section(out: &mut String, scale: Scale, n: usize, holes: usize, rows: &[&Row]) {
    let configs = configs_of(rows);
    let boards = boards_of(rows);
    let tiers = scale.tiers();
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
        "Share of the boards that give a puzzle of exactly the wanted tier, and of the boards that give all of {}:\n",
        first_three(scale)
    );
    let mut body = Vec::new();
    for &config in &configs {
        let mut line = vec![config.to_string()];
        for &target in &tiers {
            let all = of(config, target);
            let exact = all.iter().filter(|r| r.exact).count();
            line.push(share(exact, all.len(), boards.len()));
        }
        line.push(three_tiers(scale, rows, config).map_or_else(
            || "–".into(),
            |(part, whole)| share(part, whole, boards.len()),
        ));
        body.push(line);
    }
    let span = format!("{} to {}", tiers[0], tiers[2]);
    let mut head = vec!["variant"];
    head.extend(&tiers);
    head.push(&span);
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

    // The same puzzles in named techniques.
    let rated = |config: &str, target: &str| -> Vec<&Row> {
        exact_of(config, target)
            .into_iter()
            .filter(|r| r.named.is_some())
            .collect()
    };
    fn named(row: &Row) -> &crate::study::Named {
        row.named.as_ref().expect("a rated row")
    }
    if rows.iter().any(|r| r.named.is_some()) {
        let _ = writeln!(
            out,
            "The same puzzles in named techniques, always taking the cheapest technique that has a step. *steps* and *techniques*: the steps above the basic rung and the different techniques among them (medians). *no what-if*: the puzzles solved without one. *lowest rung*: the puzzles by the lowest rung of the ladder that solves them.\n"
        );
        let mut body = Vec::new();
        for &config in &configs {
            for &target in &tiers {
                let exact = rated(config, target);
                if exact.is_empty() {
                    continue;
                }
                let above = |r: &Row| named(r).steps_where(|t| !RUNGS[0].cap.contains(t));
                let kinds = |r: &Row| {
                    named(r)
                        .used()
                        .filter(|&t| !RUNGS[0].cap.contains(t))
                        .count()
                };
                let what_ifs = |r: &Row| named(r).steps_where(|t| t.what_if_depth().is_some());
                body.push(vec![
                    config.to_string(),
                    target.to_string(),
                    exact.len().to_string(),
                    show(median_of(&exact, |r| f64::from(above(r)))),
                    show(median_of(&exact, |r| kinds(r) as f64)),
                    percent(
                        exact
                            .iter()
                            .filter(|r| named(r).solved && what_ifs(r) == 0)
                            .count(),
                        exact.len(),
                    ),
                    show(median_of(&exact, |r| f64::from(what_ifs(r)))),
                    rungs_of(&exact),
                ]);
            }
        }
        table(
            out,
            &[
                "variant",
                "tier",
                "puzzles",
                "steps",
                "techniques",
                "no what-if",
                "what-if steps",
                "lowest rung",
            ],
            &body,
        );

        let _ = writeln!(
            out,
            "Steps per puzzle of each technique after the four basic ones (means; a dot for none at all). *flow* belongs to the basic rung and is not among the steps of the table above.\n"
        );
        let techniques: Vec<Technique> = beyond_basic().collect();
        let mut body = Vec::new();
        for &config in &configs {
            for &target in &tiers {
                let exact = rated(config, target);
                if exact.is_empty() {
                    continue;
                }
                let mut line = vec![config.to_string(), target.to_string()];
                for &technique in &techniques {
                    let steps: u32 = exact
                        .iter()
                        .map(|r| named(r).steps[technique.position() - 1])
                        .sum();
                    line.push(if steps == 0 {
                        "·".into()
                    } else {
                        format!("{:.1}", f64::from(steps) / exact.len() as f64)
                    });
                }
                body.push(line);
            }
        }
        let mut head = vec!["variant", "tier"];
        head.extend(techniques.iter().map(|t| t.id()));
        table(out, &head, &body);
    }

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

/// The report for the rows of one or more runs of `lab study`: for each scale
/// a summary over all board sizes, then one section per board size and number
/// of blocked cells, in ascending order. Rows of both scales give two parts
/// with a heading each. The rows have to be [`distinct`].
pub fn report(rows: &[Row]) -> String {
    let parts: Vec<(Scale, Vec<&Row>)> = Scale::ALL
        .into_iter()
        .map(|scale| {
            let of_scale = rows.iter().filter(|r| r.scale == scale.id()).collect();
            (scale, of_scale)
        })
        .filter(|(_, of_scale): &(Scale, Vec<&Row>)| !of_scale.is_empty())
        .collect();
    let mut out = String::new();
    for (scale, of_scale) in &parts {
        if parts.len() > 1 {
            let _ = writeln!(out, "# Tiers of the {} scale\n", scale.id());
        }
        let mut cells: Vec<(usize, usize)> = of_scale.iter().map(|r| (r.n, r.holes)).collect();
        cells.sort_unstable();
        cells.dedup();
        summary(&mut out, *scale, &cells, of_scale);
        for (n, holes) in cells {
            let group: Vec<&Row> = of_scale
                .iter()
                .copied()
                .filter(|r| r.n == n && r.holes == holes)
                .collect();
            section(&mut out, *scale, n, holes, &group);
        }
    }
    out
}

/// Refuses rows that hold a second puzzle for the same board, configuration
/// and wanted tier of a scale. A row names its board by size, blocked cells
/// and number, and the tables count boards, so the second puzzle would be
/// taken for one of the same board: a file given twice doubles every count of
/// puzzles, and runs with two seeds merge their boards.
pub fn distinct(rows: &[Row]) -> Result<(), String> {
    let mut seen = HashSet::new();
    for row in rows {
        let key = (
            &row.scale,
            row.n,
            row.holes,
            row.board,
            &row.config,
            &row.target,
        );
        if !seen.insert(key) {
            return Err(format!(
                "two rows for board {} of {} with {} aiming at {} on the {} scale: a file given \
                 twice, or runs over the same boards, which a report cannot tell apart",
                row.board,
                cell_name(row.n, row.holes),
                row.config,
                row.target,
                row.scale
            ));
        }
    }
    Ok(())
}

/// Reads rows written by `lab study`, one JSON object per line.
pub fn parse_rows(text: &str) -> Result<Vec<Row>, String> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(number, line)| {
            let row: Row =
                serde_json::from_str(line).map_err(|e| format!("line {}: {e}", number + 1))?;
            let Some(scale) = Scale::from_id(&row.scale) else {
                return Err(format!(
                    "line {}: unknown scale '{}'",
                    number + 1,
                    row.scale
                ));
            };
            let tiers = scale.tiers();
            for tier in [&row.target, &row.tier] {
                if !tiers.contains(&tier.as_str()) {
                    return Err(format!(
                        "line {}: the {} scale has no tier '{tier}'",
                        number + 1,
                        scale.id()
                    ));
                }
            }
            if let Some(named) = &row.named {
                if named.steps.len() != Technique::COUNT || named.marks.len() != Technique::COUNT {
                    return Err(format!(
                        "line {}: the steps are not those of the ladder",
                        number + 1
                    ));
                }
            }
            Ok(row)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::study::{Plan, Scale, configs, run};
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
        assert_eq!(percent(2, 3), "67%");
        assert_eq!(percent(0, 0), "–");
        // An exact half goes to the even neighbour.
        assert_eq!(percent(1, 200), "0%");
        assert_eq!(percent(3, 200), "2%");
        assert_eq!(percent(5, 200), "2%");
        assert_eq!(percent(199, 200), "100%");
    }

    /// A row of the agnostic scale for a 6×6 board that says nothing but what
    /// the arguments say.
    fn row(board: u64, config: &str, target: &str, exact: bool) -> Row {
        Row {
            n: 6,
            holes: 0,
            board,
            scale: "agnostic".into(),
            config: config.into(),
            target: target.into(),
            tier: if exact { target } else { "easy" }.into(),
            exact,
            attempts: 1,
            millis: 1.0,
            unique: true,
            clues: ClueStats::default(),
            giveaways: 0,
            open_sides: 60,
            first_pass_easy: 60,
            first_pass_all: 60,
            depth_tier: "P".into(),
            what_ifs: [0; 4],
            deepest: 0,
            named: None,
        }
    }

    /// The line of a table that starts with the given cells.
    fn line_of<'a>(text: &'a str, start: &str) -> &'a str {
        text.lines()
            .find(|line| line.starts_with(start))
            .unwrap_or_else(|| panic!("no line {start:?} in\n{text}"))
    }

    #[test]
    fn shares_are_of_the_boards_a_configuration_was_measured_on() {
        let mut rows = Vec::new();
        // Walls on four boards: one misses the medium tier, one the hard one.
        for board in 0..4 {
            rows.push(row(board, "walls", "easy", true));
            rows.push(row(board, "walls", "medium", board != 2));
            rows.push(row(board, "walls", "hard", board != 1));
        }
        // Numbers on six boards, as from a second run: one misses the hard
        // tier.
        for board in 0..6 {
            rows.push(row(board, "posts", "easy", true));
            rows.push(row(board, "posts", "medium", true));
            rows.push(row(board, "posts", "hard", board != 5));
        }
        // Lakes at two of the three tiers, and at all three on no board.
        for board in 0..3 {
            rows.push(row(board, "lakes", "easy", true));
            rows.push(row(board, "lakes", "medium", true));
        }
        rows.push(row(3, "lakes", "hard", true));
        assert_eq!(distinct(&rows), Ok(()));
        let text = report(&rows);
        assert!(
            text.contains("6 boards, 37 puzzles; 0 of them without"),
            "{text}"
        );
        let head = "| variant | easy | medium | hard | expert | minimal | easy to hard |";
        assert!(text.contains(head), "{text}");
        // A share of fewer boards than the six of the table names its whole.
        assert_eq!(
            line_of(&text, "| walls | 100%"),
            "| walls | 100% of 4 | 75% of 4 | 75% of 4 | – | – | 50% of 4 |"
        );
        assert_eq!(
            line_of(&text, "| posts | 100%"),
            "| posts | 100% | 100% | 83% | – | – | 83% |"
        );
        assert_eq!(
            line_of(&text, "| lakes | 100%"),
            "| lakes | 100% of 3 | 100% of 3 | 100% of 1 | – | – | – |"
        );
        // The summary has the same shares, and no line for the lakes.
        let top = &text[..text.find("## 6×6\n").expect("the section")];
        assert!(
            top.contains("| boards | 6 |\n| walls | 50% of 4 |\n| posts | 83% |\n\n"),
            "{top}"
        );
        assert!(
            top.contains("| walls | 1.0 / 1.0 |\n| posts | 1.0 / 1.0 |\n| lakes | 1.0 / 1.0 |")
        );

        // Each run alone has the same shares of its configurations, of all
        // of its boards.
        let of = |config: &str| -> Vec<Row> {
            rows.iter()
                .filter(|r| r.config == config)
                .cloned()
                .collect()
        };
        let alone = report(&of("walls"));
        assert!(
            alone.contains("| boards | 4 |\n| walls | 50% |\n\n"),
            "{alone}"
        );
        assert_eq!(
            line_of(&alone, "| walls | 100%"),
            "| walls | 100% | 75% | 75% | – | – | 50% |"
        );
    }

    #[test]
    fn tables_of_puzzles_count_the_exact_ones_and_tables_of_times_all() {
        let mut rows = Vec::new();
        // Four easy puzzles: a group of even size.
        let clues = [10, 11, 12, 20];
        let first_pass = [12, 30, 42, 60];
        let what_ifs = [[1, 0, 0, 0], [2, 1, 0, 0], [0, 0, 0, 0], [3, 0, 1, 0]];
        let depths = ["D1", "D2", "P", "D4"];
        for board in 0..4 {
            let mut easy = row(board as u64, "walls", "easy", true);
            easy.clues.total = clues[board];
            easy.clues.walls = clues[board];
            easy.giveaways = board;
            easy.first_pass_easy = first_pass[board];
            easy.what_ifs = what_ifs[board];
            easy.depth_tier = depths[board].into();
            rows.push(easy);
        }
        // Three medium puzzles and one that missed the tier, which is in the
        // table of the times only.
        let millis = [4.0, 1.0, 100.0, 2.0];
        let attempts = [1, 1, 4, 2];
        for board in 0..4 {
            let mut medium = row(board as u64, "walls", "medium", board != 2);
            medium.clues.total = if board == 2 { 99 } else { 7 + 2 * board };
            medium.clues.walls = 3;
            medium.clues.lakes = if board == 2 { 99 } else { board };
            medium.millis = millis[board];
            medium.attempts = attempts[board];
            rows.push(medium);
        }
        let text = report(&rows);
        assert_eq!(
            line_of(&text, "| walls | easy | 4 |"),
            "| walls | easy | 4 | 11.5 | 11.5 walls | 1.5 | 60% | 100% | 2 | 0.5 | P 1, D1 1, D2 1, D4 1 |"
        );
        assert_eq!(
            line_of(&text, "| walls | medium | 3 |"),
            "| walls | medium | 3 | 9 | 3 walls, 1 lakes | 0 | 100% | 100% | 0 | 0 | P 3 |"
        );
        assert_eq!(
            line_of(&text, "| walls | medium | 3.0 |"),
            "| walls | medium | 3.0 | 100.0 | 100.0 | 2.00 |"
        );
        assert_eq!(
            line_of(&text, "| walls | easy | 1.0 |"),
            "| walls | easy | 1.0 | 1.0 | 1.0 | 1.00 |"
        );
        // No row has a one-way side or is rated in named techniques, and no
        // configuration aims at a third tier.
        assert!(!text.contains("One-way sides"), "{text}");
        assert!(!text.contains("named techniques"), "{text}");
        assert!(!text.contains("## Summary"), "{text}");

        // The third tier alone gives a summary of the times.
        let hard = [
            row(0, "walls", "hard", true),
            row(1, "walls", "hard", false),
        ];
        let text = report(&hard);
        assert!(
            text.starts_with("## Summary\n\nTime to make one hard puzzle"),
            "{text}"
        );
        assert!(text.contains("| walls | 1.0 / 1.0 |\n\n## 6×6\n"), "{text}");
    }

    #[test]
    fn tables_of_techniques_and_of_one_way_sides() {
        let named = |steps: [(usize, u32); 5], solved: bool| {
            let mut counts = vec![0; Technique::COUNT];
            for (position, n) in steps {
                counts[position - 1] += n;
            }
            Some(crate::study::Named {
                marks: counts.clone(),
                steps: counts,
                solved,
            })
        };
        let position = |technique: Technique| technique.position();
        let (flow, junction) = (position(Technique::Flow), position(Technique::Junction));
        let blocks = position(Technique::BlockPatterns);
        let colours = position(Technique::ColourCount);
        let what_if = position(Technique::WhatIf1);
        let mut rows = Vec::new();
        // Two hard puzzles: one of the local rung, one that needs a what-if.
        let mut local = row(0, "walls", "hard", true);
        local.named = named(
            [(1, 5), (2, 5), (flow, 2), (junction, 3), (blocks, 1)],
            true,
        );
        let mut deep = row(1, "walls", "hard", true);
        deep.named = named(
            [(1, 4), (2, 4), (junction, 2), (colours, 2), (what_if, 1)],
            true,
        );
        // A puzzle that the ladder does not solve.
        let mut unsolved = row(0, "walls", "expert", true);
        unsolved.named = named([(1, 3), (1, 0), (1, 0), (1, 0), (1, 0)], false);
        // One that missed its tier is in neither table.
        let mut missed = row(2, "walls", "hard", false);
        missed.named = named([(what_if, 9), (1, 0), (1, 0), (1, 0), (1, 0)], true);
        rows.extend([local, deep, unsolved, missed]);
        // Three puzzles with one-way sides and one without any.
        for (board, (live, dead)) in [(3, 1), (1, 4), (0, 4), (0, 0)].into_iter().enumerate() {
            let mut easy = row(board as u64, "oneway", "easy", true);
            easy.clues.one_way_live = live;
            easy.clues.one_way_dead = dead;
            rows.push(easy);
        }
        let text = report(&rows);
        assert_eq!(
            line_of(&text, "| walls | hard | 2 |"),
            "| walls | hard | 2 | 0 | – | 0 | 100% | 100% | 0 | 0 | P 2 |"
        );
        let rated: Vec<&str> = text
            .lines()
            .filter(|line| line.starts_with("| walls | hard | "))
            .collect();
        assert_eq!(
            rated[1..3],
            [
                "| walls | hard | 2 | 4.5 | 2.5 | 50% | 0.5 | local 1, what-if-1 1 |",
                "| walls | hard | 1.0 | 2.5 | · | · | · | 0.5 | · | 1.0 | · | 0.5 | · | · | · |",
            ]
        );
        assert_eq!(
            line_of(&text, "| walls | expert | 1 | 0 | 0 |"),
            "| walls | expert | 1 | 0 | 0 | 0% | 0 | none 1 |"
        );
        // The rows without a rating are not in the tables of the techniques.
        assert_eq!(text.matches("| oneway | easy | ").count(), 3, "{text}");
        assert_eq!(
            line_of(&text, "| oneway | easy | 3 |"),
            "| oneway | easy | 3 | 20% | 33% |"
        );
    }

    #[test]
    fn rows_for_the_same_puzzle_are_refused() {
        let first = row(1, "walls", "easy", true);
        let mut others = vec![first.clone()];
        for change in [
            |r: &mut Row| r.scale = "named".into(),
            |r: &mut Row| r.n = 8,
            |r: &mut Row| r.holes = 2,
            |r: &mut Row| r.board = 0,
            |r: &mut Row| r.config = "posts".into(),
            |r: &mut Row| r.target = "medium".into(),
        ] {
            let mut other = first.clone();
            change(&mut other);
            others.push(other);
        }
        assert_eq!(distinct(&others), Ok(()));
        // The same board again, whatever came out of it.
        let mut again = row(1, "walls", "easy", false);
        again.millis = 7.0;
        others.push(again);
        let why = distinct(&others).expect_err("a second puzzle for one board");
        assert!(
            why.starts_with(
                "two rows for board 1 of 6×6 with walls aiming at easy on the agnostic scale:"
            ),
            "{why}"
        );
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
        let every = configs(Scale::Agnostic, &VariantId::ALL, &[0, 1, 2, 3, 4]);
        let rows = run(&plan, &every, &|_, _| {});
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
        // Rows of one scale give no part headings.
        assert!(!text.contains("\n# "), "{text}");
    }

    #[test]
    fn rows_of_both_scales_give_two_parts_with_their_own_tiers() {
        let plan = Plan {
            seed: 4,
            cells: vec![(6, 0)],
            boards: 3,
            attempts: 2,
            threads: 2,
        };
        let some = [VariantId::Posts, VariantId::OneWay];
        let mut rows = run(
            &plan,
            &configs(Scale::Named, &some, &[0, 1, 2, 3, 4]),
            &|_, _| {},
        );
        let agnostic = configs(Scale::Agnostic, &[VariantId::Posts], &[0, 1, 2]);
        rows.extend(run(&plan, &agnostic, &|_, _| {}));
        let text = report(&rows);
        let first = text
            .find("# Tiers of the agnostic scale\n")
            .expect("the agnostic part");
        let second = text
            .find("# Tiers of the named scale\n")
            .expect("the named part");
        assert!(first < second);
        let (agnostic, named) = (&text[first..second], &text[second..]);
        assert!(agnostic.contains("each of the tiers easy, medium and hard:"));
        assert!(agnostic.contains("Time to make one hard puzzle"));
        assert!(agnostic.contains("3 boards, 9 puzzles;"));
        assert!(named.contains("each of the tiers basic, local and regions:"));
        assert!(named.contains("Time to make one regions puzzle"));
        assert!(named.contains("3 boards, 33 puzzles;"));
        assert!(named.contains(
            "| variant | basic | local | regions | what-if-1 | what-if-2 | basic to regions |"
        ));
        // A puzzle of the basic rung has no step above it and no what-if.
        assert!(
            named.contains("| posts | basic | 3 | 0 | 0 | 100% | 0 | basic 3 |"),
            "{named}"
        );
        // Following the flow shows in the table of the techniques only.
        let head = "| variant | tier | flow | junction | inside-outside | corner-audit | \
                    cell-patterns | block-patterns | two-ways-in | colour-count | wide-patterns | \
                    what-if-1 | what-if-2 | what-if-4 | what-if-deep |";
        assert_eq!(text.matches(head).count(), 2, "{text}");
        let flow = named
            .lines()
            .find(|l| l.starts_with("| oneway-tutorial | basic | "))
            .and_then(|l| l.split(" | ").nth(2))
            .expect("the flow steps of the tutorial");
        assert!(flow.parse::<f64>().is_ok_and(|steps| steps > 0.0), "{flow}");

        // Rows that are not rows of a study.
        let line = |row: &Row| serde_json::to_string(row).expect("a row");
        let mut odd = rows[0].clone();
        odd.scale = "depth".into();
        assert!(parse_rows(&line(&odd)).is_err());
        let mut odd = rows[0].clone();
        odd.target = "hard".into();
        assert!(parse_rows(&line(&odd)).is_err());
        let mut odd = rows[0].clone();
        odd.named.as_mut().expect("rated").steps.pop();
        assert!(parse_rows(&line(&odd)).is_err());
        assert_eq!(parse_rows(&line(&rows[0])), Ok(vec![rows[0].clone()]));
    }
}
