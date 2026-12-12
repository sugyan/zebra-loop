//! For every variant: thin the full draft directly under each tier's cap and
//! report which tier the result really has (the easiest tier whose cap accepts
//! it), with the clues that are left.
//!
//! ```sh
//! cargo run --release -p lab-variants --example direct -- 8 40 0
//! ```
//! The arguments are the board size, the number of boards and the number of
//! blocked cells.

use lab_core::{Rng64, sub_seed};
use lab_frontier::sample_board;
use lab_variants::{
    ClueStats, OneWayOrder, OneWayProfile, Options, PostBias, Tier, VariantId, clue_stats, draft,
    reduce,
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
        (VariantId::Posts, base.clone(), "posts".into()),
        (
            VariantId::Posts,
            Options {
                post_bias: PostBias::KeepThrees,
                ..base.clone()
            },
            "posts keep-threes".into(),
        ),
    ];
    for order in [
        OneWayOrder::UnusedFirst,
        OneWayOrder::Random,
        OneWayOrder::UsedFirst,
    ] {
        for dead in [100u8, 30, 0] {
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

    println!("{n}x{n}, {holes} blocked, {boards} boards; each cap applied to the full draft");
    println!(
        "{:<26} {:<8} {:>24} {:>6} {:>6} {:>6} {:>5} {:>5} {:>5} {:>5} {:>6} {:>6} {:>8}",
        "config",
        "cap",
        "real tier E/M/H/X/min",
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
        for (t, tier) in Tier::ALL.into_iter().enumerate() {
            let mut real = [0usize; 5];
            let mut rows: Vec<(ClueStats, f64)> = Vec::new();
            for i in 0..boards {
                let seed = sub_seed(sub_seed(sub_seed(2026, n as u64), holes as u64), i);
                let lp = sample_board(n, holes, &mut Rng64::new(seed)).expect("a board");
                let mut rng = Rng64::new(sub_seed(seed, 1));
                let (mut d, order) = draft(*variant, &lp, opts, &mut rng);
                let started = std::time::Instant::now();
                let mut cap = tier.cap(*variant);
                reduce(&mut d, &order, cap.as_mut());
                let millis = started.elapsed().as_secs_f64() * 1e3;
                let puzzle = d.puzzle();
                let actual = Tier::ALL
                    .into_iter()
                    .position(|lower| lower.cap(*variant)(&puzzle))
                    .expect("the unique cap accepts");
                real[actual] += 1;
                if actual == t {
                    rows.push((clue_stats(&puzzle, &lp), millis));
                }
            }
            let med = |f: &dyn Fn(&ClueStats) -> usize| {
                median(&mut rows.iter().map(|r| f(&r.0) as f64).collect::<Vec<_>>())
            };
            let mut shares: Vec<f64> = rows
                .iter()
                .filter(|r| r.0.n_one_way() > 0)
                .map(|r| r.0.one_way_live as f64 / r.0.n_one_way() as f64)
                .collect();
            let worst = rows.iter().map(|r| r.1).fold(0.0, f64::max);
            let mut times: Vec<f64> = rows.iter().map(|r| r.1).collect();
            println!(
                "{:<26} {:<8} {:>24} {:>6} {:>6} {:>6} {:>5} {:>5} {:>5} {:>5} {:>6} {:>6.0} {:>5.1}({:.0})",
                if t == 0 { name.as_str() } else { "" },
                tier.id(),
                format!(
                    "{}/{}/{}/{}/{}",
                    real[0], real[1], real[2], real[3], real[4]
                ),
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
