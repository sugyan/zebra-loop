//! `lab`: sample export, verification and measurements for the rule lab.

mod boards;
mod notes;
mod report;
mod samples;
mod steps;
mod study;
mod verify;

use std::process::ExitCode;

use lab_variants::VariantId;

use crate::study::Scale;

const USAGE: &str = "\
usage:
  lab samples [--seed N] [--variants LIST] [--boards N] [--attempts N]
              [--candidates N] [--out FILE]
      Writes the puzzles of the sample page as JSON (to FILE, or to the
      standard output). LIST is a comma-separated choice of
      walls, posts, oneway, fords, lakes; the default is all of them.
      The exit status is 1 if a planned sample could not be made.

  lab verify FILE [--limit N]
      Checks a sample file from scratch: ids, solutions, uniqueness (by
      search, and by listing every loop of boards with at most N loops),
      tiers, steps and texts. The exit status is 1 if anything is wrong,
      also where a sample cannot be read: it is named, and the others are
      still checked. Only a file of the version that lab samples writes is
      checked.

  lab study [--seed N] [--sizes LIST] [--holes LIST] [--boards N]
            [--variants LIST] [--scale NAME] [--tiers LIST] [--attempts N]
            [--threads N] [--out FILE]
      Makes one puzzle per tier for every variant from the same boards and
      writes one JSON line per puzzle (to FILE, or to the standard output).
      The defaults are sizes 6,8 with 0 and 2 blocked cells and 20 boards
      each. The scale gives the tiers: agnostic (the default) has easy,
      medium, hard, expert, minimal, which are what-ifs by depth; named has
      basic, local, regions, what-if-1, what-if-2, which are the rungs of
      the ladder of named techniques. Without --tiers every tier is made.
      The exit status is 1 if a board could not be drawn, which happens
      with many blocked cells: that board has no line.

  lab report FILE... [--out FILE]
      Turns the lines of one or more runs of lab study into Markdown tables.
      The runs must not share a board: the lines of two seeds do not mix.

  A value may follow its option after a space or an equals sign. Everything
  after a lone -- is taken as a file name. The exit status is 2 if a command
  cannot do its work: for a wrong command line, for a file that cannot be
  read or written and for a file that is not what the command takes.
";

/// Why a command did not run to its end. Both end with status 2.
#[derive(Debug, PartialEq, Eq)]
enum Failure {
    /// The command line is wrong: the usage text follows the message.
    Usage(String),
    /// A file cannot be read or written, or is not what it should be.
    Trouble(String),
}

impl From<String> for Failure {
    fn from(why: String) -> Failure {
        Failure::Usage(why)
    }
}

impl From<&str> for Failure {
    fn from(why: &str) -> Failure {
        Failure::Usage(why.into())
    }
}

/// Command-line arguments after the command name: `--name value` or
/// `--name=value` options and everything else.
#[derive(Debug, PartialEq, Eq)]
struct Args {
    options: Vec<(String, String)>,
    rest: Vec<String>,
}

impl Args {
    fn parse(args: &[String], known: &[&str]) -> Result<Args, String> {
        let mut options = Vec::new();
        let mut rest = Vec::new();
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            if arg == "--" {
                // Everything after it is a plain argument, dashes or not.
                rest.extend(args.cloned());
                break;
            }
            let Some(body) = arg.strip_prefix("--") else {
                if arg.len() > 1 && arg.starts_with('-') {
                    return Err(format!("unknown option {arg}"));
                }
                rest.push(arg.clone());
                continue;
            };
            let (name, value) = match body.split_once('=') {
                Some((name, value)) => (name.to_string(), Some(value.to_string())),
                None => (body.to_string(), None),
            };
            if !known.contains(&name.as_str()) {
                return Err(format!("unknown option --{name}"));
            }
            if options.iter().any(|(seen, _)| *seen == name) {
                return Err(format!("--{name} is given twice"));
            }
            let value = match value {
                Some(value) => value,
                // The next word, unless it is an option itself: a value that
                // starts with two dashes has to come after an equals sign.
                None => args
                    .next()
                    .filter(|next| !next.starts_with("--"))
                    .cloned()
                    .ok_or_else(|| format!("--{name} needs a value"))?,
            };
            options.push((name, value));
        }
        Ok(Args { options, rest })
    }

    fn get(&self, name: &str) -> Option<&str> {
        self.options
            .iter()
            .find(|(seen, _)| seen == name)
            .map(|(_, value)| value.as_str())
    }

    fn number<T: std::str::FromStr>(&self, name: &str, default: T) -> Result<T, String> {
        match self.get(name) {
            Some(text) => text
                .parse()
                .map_err(|_| format!("--{name}: {text:?} is not a number in range")),
            None => Ok(default),
        }
    }
}

/// Writes to the standard output. A reader that has gone away is not an
/// error of ours: the rest of the output is dropped and the status stands.
fn emit(text: &str) -> Result<(), Failure> {
    use std::io::Write as _;
    let mut out = std::io::stdout().lock();
    match out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
        Err(e) => Err(Failure::Trouble(format!(
            "cannot write to the standard output: {e}"
        ))),
    }
}

/// Writes `text` to the file named by `--out`, or to the standard output.
fn deliver(args: &Args, text: &str) -> Result<(), Failure> {
    match args.get("out") {
        Some(path) => std::fs::write(path, text)
            .map_err(|e| Failure::Trouble(format!("cannot write {path}: {e}"))),
        None => emit(text),
    }
}

fn read(path: &str) -> Result<String, Failure> {
    std::fs::read_to_string(path).map_err(|e| Failure::Trouble(format!("cannot read {path}: {e}")))
}

fn variants_of(list: Option<&str>) -> Result<Vec<VariantId>, String> {
    let Some(list) = list else {
        return Ok(VariantId::ALL.to_vec());
    };
    let mut variants = Vec::new();
    for name in list.split(',') {
        let variant: VariantId = name.trim().parse()?;
        if variants.contains(&variant) {
            return Err(format!("the variant {variant} is listed twice"));
        }
        variants.push(variant);
    }
    Ok(variants)
}

fn scale_of(name: Option<&str>) -> Result<Scale, String> {
    let Some(name) = name else {
        return Ok(Scale::Agnostic);
    };
    Scale::from_id(name.trim()).ok_or_else(|| format!("unknown scale '{name}'"))
}

/// A choice of the tiers of a scale, as indexes into [`Scale::tiers`].
fn tiers_of(scale: Scale, list: Option<&str>) -> Result<Vec<usize>, String> {
    let all = scale.tiers();
    let Some(list) = list else {
        return Ok((0..all.len()).collect());
    };
    let mut tiers = Vec::new();
    for name in list.split(',') {
        let name = name.trim();
        let tier = all.iter().position(|&id| id == name).ok_or_else(|| {
            format!(
                "unknown tier '{name}': the {} scale has {}",
                scale.id(),
                all.join(", ")
            )
        })?;
        if tiers.contains(&tier) {
            return Err(format!("the tier {name} is listed twice"));
        }
        tiers.push(tier);
    }
    Ok(tiers)
}

fn cmd_samples(args: &[String]) -> Result<ExitCode, Failure> {
    let args = Args::parse(
        args,
        &[
            "seed",
            "variants",
            "boards",
            "attempts",
            "candidates",
            "out",
        ],
    )?;
    if let Some(extra) = args.rest.first() {
        return Err(format!("unexpected argument {extra:?}").into());
    }
    let defaults = samples::Search::default();
    let search = samples::Search {
        seed: args.number("seed", defaults.seed)?,
        boards: args.number("boards", defaults.boards)?,
        attempts: args.number("attempts", defaults.attempts)?,
        candidates: args.number("candidates", defaults.candidates)?,
    };
    if search.boards == 0 || search.attempts == 0 || search.candidates == 0 {
        return Err("--boards, --attempts and --candidates must be at least 1".into());
    }
    let variants = variants_of(args.get("variants"))?;
    let (file, missing) =
        samples::sample_file(&variants, &samples::PLAN, &samples::LINE_PLAN, &search);
    for line in &missing {
        eprintln!("lab samples: left out {line}");
    }
    let mut json = serde_json::to_string(&file).expect("a sample file is plain data");
    json.push('\n');
    deliver(&args, &json)?;
    if let Some(path) = args.get("out") {
        eprintln!(
            "lab samples: wrote {} samples to {path}",
            file.samples.len()
        );
    }
    Ok(if missing.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn cmd_verify(args: &[String]) -> Result<ExitCode, Failure> {
    let args = Args::parse(args, &["limit"])?;
    let [path] = args.rest.as_slice() else {
        return Err("verify takes exactly one file".into());
    };
    let limit = args.number("limit", verify::DEFAULT_ENUMERATION_LIMIT)?;
    let verdict = verify::verify(&read(path)?, limit)
        .map_err(|why| Failure::Trouble(format!("{path}: {why}")))?;
    let mut text = String::new();
    let mut bad = 0;
    let mut unlisted = 0;
    for report in &verdict.samples {
        if report.ok() {
            text.push_str(&format!(
                "ok    {}: {}\n",
                report.id,
                report.notes.join(", ")
            ));
            unlisted += usize::from(report.enumeration_skipped);
        } else {
            bad += 1;
            text.push_str(&format!("WRONG {}:\n", report.id));
            for problem in &report.problems {
                text.push_str(&format!("        {problem}\n"));
            }
        }
    }
    for problem in &verdict.problems {
        text.push_str(&format!("WRONG file: {problem}\n"));
    }
    text.push_str(&format!(
        "{} samples, {} wrong; uniqueness proved by search for all good ones, and by listing every loop for all but {} of them\n",
        verdict.samples.len(),
        bad,
        unlisted
    ));
    emit(&text)?;
    Ok(if verdict.ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

/// A comma-separated list of different numbers.
fn numbers(args: &Args, name: &str, default: &[usize]) -> Result<Vec<usize>, String> {
    let Some(list) = args.get(name) else {
        return Ok(default.to_vec());
    };
    let mut numbers = Vec::new();
    for part in list.split(',') {
        let number: usize = part
            .trim()
            .parse()
            .map_err(|_| format!("--{name}: {part:?} is not a number"))?;
        if numbers.contains(&number) {
            return Err(format!("--{name}: {number} is listed twice"));
        }
        numbers.push(number);
    }
    Ok(numbers)
}

fn cmd_study(args: &[String]) -> Result<ExitCode, Failure> {
    let known = [
        "seed", "sizes", "holes", "boards", "variants", "scale", "tiers", "attempts", "threads",
        "out",
    ];
    let args = Args::parse(args, &known)?;
    if let Some(extra) = args.rest.first() {
        return Err(format!("unexpected argument {extra:?}").into());
    }
    let sizes = numbers(&args, "sizes", &[6, 8])?;
    let holes = numbers(&args, "holes", &[0, 2])?;
    if let Some(bad) = sizes.iter().find(|&&n| !(2..=lab_core::MAX_N).contains(&n)) {
        return Err(format!("--sizes: no boards of size {bad}").into());
    }
    let cells: Vec<(usize, usize)> = sizes
        .iter()
        .flat_map(|&n| holes.iter().map(move |&k| (n, k)))
        .collect();
    for &(n, k) in &cells {
        if let Some(why) = study::no_board(n, k) {
            let cells = if k == 1 { "cell" } else { "cells" };
            return Err(
                format!("there is no {n}×{n} board with {k} blocked {cells}: {why}").into(),
            );
        }
    }
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let plan = study::Plan {
        seed: args.number("seed", 1)?,
        cells,
        boards: args.number("boards", 20)?,
        attempts: args.number("attempts", 4)?,
        threads: args.number("threads", cores)?,
    };
    if plan.boards == 0 || plan.attempts == 0 || plan.threads == 0 {
        return Err("--boards, --attempts and --threads must be at least 1".into());
    }
    let scale = scale_of(args.get("scale"))?;
    let configs = study::configs(
        scale,
        &variants_of(args.get("variants"))?,
        &tiers_of(scale, args.get("tiers"))?,
    );
    let rows = study::run(&plan, &configs, &|done, total| {
        if done % 10 == 0 || done == total {
            eprintln!("lab study: {done} of {total} boards");
        }
    });
    let mut text = String::new();
    for row in &rows {
        text.push_str(&serde_json::to_string(row).expect("a row is plain data"));
        text.push('\n');
    }
    deliver(&args, &text)?;
    if let Some(path) = args.get("out") {
        eprintln!("lab study: wrote {} puzzles to {path}", rows.len());
    }
    let undrawn = study::undrawn(&plan, &rows);
    for ((n, k), index) in &undrawn {
        eprintln!("lab study: found no {n}×{n} board with {k} blocked cells for board {index}");
    }
    Ok(if undrawn.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn cmd_report(args: &[String]) -> Result<ExitCode, Failure> {
    let args = Args::parse(args, &["out"])?;
    if args.rest.is_empty() {
        return Err("report takes at least one file".into());
    }
    let mut rows = Vec::new();
    for path in &args.rest {
        let parsed = report::parse_rows(&read(path)?)
            .map_err(|why| Failure::Trouble(format!("{path}: {why}")))?;
        rows.extend(parsed);
    }
    report::distinct(&rows).map_err(Failure::Trouble)?;
    deliver(&args, &report::report(&rows))?;
    Ok(ExitCode::SUCCESS)
}

fn run() -> Result<ExitCode, Failure> {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|arg| format!("the argument {arg:?} is not valid Unicode"))
        })
        .collect::<Result<_, _>>()?;
    match args.first().map(String::as_str) {
        Some("samples") => cmd_samples(&args[1..]),
        Some("verify") => cmd_verify(&args[1..]),
        Some("study") => cmd_study(&args[1..]),
        Some("report") => cmd_report(&args[1..]),
        Some("help" | "--help" | "-h") => emit(USAGE).map(|()| ExitCode::SUCCESS),
        Some(other) => Err(format!("unknown command {other:?}").into()),
        None => Err("no command".into()),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(Failure::Usage(why)) => {
            eprintln!("lab: {why}\n\n{USAGE}");
            ExitCode::from(2)
        }
        Err(Failure::Trouble(why)) => {
            eprintln!("lab: {why}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(words: &[&str]) -> Result<Args, String> {
        let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        Args::parse(&words, &["out", "limit"])
    }

    #[test]
    fn options_take_a_value_after_a_space_or_an_equals_sign() {
        let args = parse(&["a.json", "--limit", "5", "--out=b.json", "c.json"]).expect("fine");
        assert_eq!(args.get("limit"), Some("5"));
        assert_eq!(args.get("out"), Some("b.json"));
        assert_eq!(args.get("seed"), None);
        assert_eq!(args.rest, ["a.json", "c.json"]);
        assert_eq!(args.number("limit", 0u128), Ok(5));
        assert_eq!(args.number("seed", 7u64), Ok(7));
        assert!(args.number::<u8>("out", 0).is_err());
        // A value with dashes goes after the equals sign, a lone dash is a word.
        let args = parse(&["--out=--odd", "-"]).expect("fine");
        assert_eq!(args.get("out"), Some("--odd"));
        assert_eq!(args.rest, ["-"]);
    }

    #[test]
    fn an_option_does_not_swallow_the_next_option() {
        assert_eq!(
            parse(&["--out", "--limit", "3"]),
            Err("--out needs a value".into())
        );
        assert_eq!(parse(&["--limit"]), Err("--limit needs a value".into()));
        assert_eq!(
            parse(&["--limit", "1", "--limit=2"]),
            Err("--limit is given twice".into())
        );
        assert_eq!(parse(&["--seed", "1"]), Err("unknown option --seed".into()));
        assert_eq!(parse(&["-x", "a.json"]), Err("unknown option -x".into()));
    }

    #[test]
    fn two_dashes_end_the_options() {
        let args = parse(&["--limit", "2", "--", "--out", "-x"]).expect("fine");
        assert_eq!(args.get("limit"), Some("2"));
        assert_eq!(args.get("out"), None);
        assert_eq!(args.rest, ["--out", "-x"]);
    }

    #[test]
    fn lists_of_variants_and_tiers() {
        assert_eq!(variants_of(None), Ok(VariantId::ALL.to_vec()));
        assert_eq!(
            variants_of(Some("lakes, walls")),
            Ok(vec![VariantId::Lakes, VariantId::Walls])
        );
        assert!(variants_of(Some("walls,walls")).is_err());
        assert!(variants_of(Some("")).is_err());
        assert_eq!(tiers_of(Scale::Agnostic, None), Ok(vec![0, 1, 2, 3, 4]));
        assert_eq!(tiers_of(Scale::Agnostic, Some("hard,easy")), Ok(vec![2, 0]));
        assert!(tiers_of(Scale::Agnostic, Some("hard,hard")).is_err());
        assert!(tiers_of(Scale::Agnostic, Some("harder")).is_err());
        // Each scale has its own tiers.
        assert_eq!(
            tiers_of(Scale::Named, Some("regions, basic")),
            Ok(vec![2, 0])
        );
        assert!(tiers_of(Scale::Named, Some("hard")).is_err());
        assert!(tiers_of(Scale::Agnostic, Some("regions")).is_err());
        assert_eq!(scale_of(None), Ok(Scale::Agnostic));
        assert_eq!(scale_of(Some("named")), Ok(Scale::Named));
        assert!(scale_of(Some("depth")).is_err());
    }

    #[test]
    fn lists_of_numbers() {
        let words = ["--sizes", "6, 8", "--holes=2,2", "--boards", "3,x"];
        let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        let args = Args::parse(&words, &["sizes", "holes", "boards", "seed"]).expect("fine");
        assert_eq!(numbers(&args, "sizes", &[4]), Ok(vec![6, 8]));
        assert_eq!(numbers(&args, "seed", &[4, 5]), Ok(vec![4, 5]));
        // A number given twice would make every row of its boards twice.
        assert_eq!(
            numbers(&args, "holes", &[0]),
            Err("--holes: 2 is listed twice".into())
        );
        assert_eq!(
            numbers(&args, "boards", &[0]),
            Err("--boards: \"x\" is not a number".into())
        );
    }
}
