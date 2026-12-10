//! `lab`: sample export and verification for the rule lab.

mod boards;
mod samples;
mod steps;
mod verify;

use std::process::ExitCode;

use lab_variants::VariantId;

const USAGE: &str = "\
usage:
  lab samples [--seed N] [--variants LIST] [--boards N] [--attempts N]
              [--candidates N] [--out FILE]
      Writes the puzzles of the sample page as JSON (to FILE, or to the
      standard output). LIST is a comma-separated choice of
      walls, posts, oneway, fords, lakes; the default is all of them.

  lab verify FILE [--limit N]
      Checks a sample file from scratch: solutions, uniqueness (by search,
      and by listing every loop of boards with at most N loops), steps
      and tiers. The exit status is 1 if a sample is wrong.
";

/// Command-line arguments after the command name: `--name value` or
/// `--name=value` options and everything else.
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
            let Some(body) = arg.strip_prefix("--") else {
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
                None => args
                    .next()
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

fn cmd_samples(args: &[String]) -> Result<ExitCode, String> {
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
        return Err(format!("unexpected argument {extra:?}"));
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
    let (file, missing) = samples::sample_file(&variants, &samples::PLAN, &search);
    for line in &missing {
        eprintln!("lab samples: left out {line}");
    }
    let mut json = serde_json::to_string(&file).map_err(|e| e.to_string())?;
    json.push('\n');
    match args.get("out") {
        Some(path) => {
            std::fs::write(path, json).map_err(|e| format!("cannot write {path}: {e}"))?;
            eprintln!(
                "lab samples: wrote {} samples to {path}",
                file.samples.len()
            );
        }
        None => print!("{json}"),
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_verify(args: &[String]) -> Result<ExitCode, String> {
    let args = Args::parse(args, &["limit"])?;
    let [path] = args.rest.as_slice() else {
        return Err("verify takes exactly one file".into());
    };
    let limit = args.number("limit", verify::DEFAULT_ENUMERATION_LIMIT)?;
    let json = std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    let reports = verify::verify(&json, limit)?;
    let mut bad = 0;
    let mut skipped = 0;
    for report in &reports {
        if report.ok() {
            println!("ok    {}: {}", report.id, report.notes.join(", "));
        } else {
            bad += 1;
            println!("WRONG {}:", report.id);
            for problem in &report.problems {
                println!("        {problem}");
            }
        }
        if report.enumeration_skipped {
            skipped += 1;
        }
    }
    println!(
        "{} samples, {} wrong; uniqueness proved by search for all good ones, and by listing every loop for all but {}",
        reports.len(),
        bad,
        skipped
    );
    Ok(if bad == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("samples") => cmd_samples(&args[1..]),
        Some("verify") => cmd_verify(&args[1..]),
        Some("help" | "--help" | "-h") => {
            print!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Some(other) => Err(format!("unknown command {other:?}")),
        None => Err("no command".into()),
    };
    match result {
        Ok(code) => code,
        Err(why) => {
            eprintln!("lab: {why}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
