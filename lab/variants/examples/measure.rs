//! Prints, for every variant and knob setting, what the tier chain leaves on a
//! handful of sampled boards: clues by kind, how often each tier is a puzzle
//! of its own, the share of one-way marks the loop crosses, and the time.
//!
//! ```sh
//! cargo run --release -p lab-variants --example measure -- 8 20
//! ```
//! The arguments are the board size, the number of boards and the number of
//! blocked cells: 8, 20 and 0 where they are left out.

use lab_core::{Rng64, sub_seed};
use lab_frontier::sample_board;
use lab_variants::{
    Cap, ClueStats, OneWayOrder, OneWayProfile, Options, PostBias, Tier, VariantId, chain,
    clue_stats, draft,
};

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(|a, b| a.total_cmp(b));
    if values.is_empty() {
        f64::NAN
    } else {
        values[values.len() / 2]
    }
}

fn main() {
    let args: Vec<usize> = std::env::args()
        .skip(1)
        .map(|a| a.parse().expect("a number"))
        .collect();
    let n = args.first().copied().unwrap_or(8);
    let boards = args.get(1).copied().unwrap_or(20) as u64;
    let holes = args.get(2).copied().unwrap_or(0);

    let base = Options::default();
    let mut configs: Vec<(VariantId, Options, String)> = vec![
        (VariantId::Walls, base.clone(), "walls".into()),
        (VariantId::Fords, base.clone(), "fords".into()),
        (VariantId::Lakes, base.clone(), "lakes".into()),
    ];
    for (bias, name) in [
        (PostBias::None, "posts"),
        (PostBias::KeepThrees, "posts keep-threes"),
        (PostBias::DropThrees, "posts drop-threes"),
    ] {
        configs.push((
            VariantId::Posts,
            Options {
                post_bias: bias,
                ..base.clone()
            },
            name.into(),
        ));
    }
    for order in [
        OneWayOrder::UnusedFirst,
        OneWayOrder::Random,
        OneWayOrder::UsedFirst,
    ] {
        for dead in [100u8, 50, 20, 0] {
            let opts = Options {
                oneway_order: order,
                dead_percent: dead,
                ..base.clone()
            };
            configs.push((
                VariantId::OneWay,
                opts,
                format!("oneway {order:?} dead {dead}"),
            ));
        }
    }
    configs.push((
        VariantId::OneWay,
        Options {
            oneway_profile: OneWayProfile::Tutorial,
            ..base.clone()
        },
        "oneway tutorial".into(),
    ));

    println!("{n}x{n}, {holes} blocked, {boards} boards; medians per stage");
    println!(
        "{:<28} {:<8} {:>5} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>7} {:>8} {:>8}",
        "config",
        "stage",
        "exact",
        "clues",
        "walls",
        "posts",
        "live",
        "dead",
        "arrow",
        "lines",
        "lakes",
        "live%",
        "ms(max)"
    );
    for (variant, opts, name) in &configs {
        let mut per_stage: Vec<Vec<(ClueStats, bool, f64)>> = vec![Vec::new(); Tier::ALL.len()];
        for i in 0..boards {
            let seed = sub_seed(sub_seed(sub_seed(2026, n as u64), holes as u64), i);
            let lp = sample_board(n, holes, &mut Rng64::new(seed)).expect("a board");
            let mut rng = Rng64::new(sub_seed(seed, 1));
            let (mut d, order) = draft(*variant, &lp, opts, &mut rng);
            let mut caps: Vec<Cap<'_>> = Tier::ALL.into_iter().map(|t| t.cap(*variant)).collect();
            for (s, stage) in chain(&mut d, &order, &mut caps).into_iter().enumerate() {
                per_stage[s].push((clue_stats(&stage.puzzle, &lp), stage.exact, stage.millis));
            }
        }
        for (s, rows) in per_stage.iter().enumerate() {
            let med = |f: &dyn Fn(&ClueStats) -> usize| {
                median(&mut rows.iter().map(|r| f(&r.0) as f64).collect::<Vec<_>>())
            };
            let exact = rows.iter().filter(|r| r.1).count() as f64 / rows.len() as f64;
            let mut shares: Vec<f64> = rows
                .iter()
                .filter(|r| r.0.n_one_way() > 0)
                .map(|r| r.0.one_way_live as f64 / r.0.n_one_way() as f64)
                .collect();
            let worst = rows.iter().map(|r| r.2).fold(0.0, f64::max);
            let mut times: Vec<f64> = rows.iter().map(|r| r.2).collect();
            println!(
                "{:<28} {:<8} {:>5.2} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>7} {:>8.0} {:>5.1}({:.0})",
                if s == 0 { name.as_str() } else { "" },
                Tier::ALL[s].id(),
                exact,
                med(&|c| c.total),
                med(&|c| c.walls),
                med(&|c| c.n_posts()),
                med(&|c| c.one_way_live),
                med(&|c| c.one_way_dead),
                med(&|c| c.arrows),
                med(&|c| c.line_counts),
                format!("{}/{}", med(&|c| c.lakes), med(&|c| c.lake_cells)),
                100.0 * median(&mut shares),
                median(&mut times),
                worst,
            );
        }
    }
}
