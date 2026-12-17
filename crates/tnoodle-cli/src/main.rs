//! tnoodle-cli: print WCA scrambles from tnoodle-rs.
//!
//! Usage:
//!   tnoodle-cli <puzzle-key> [--seed S] [--count N] [--deterministic]
//!   tnoodle-cli --list
//!
//! With `--seed`, the scrambles equal TNoodle's
//! `generateSeededScrambles(seed, count)` (one shared seeded RNG). Without it,
//! fresh OS entropy is used. `--deterministic` selects the reproducible
//! virtual-clock / fixed-solver-RNG mode (see PROGRESS.md A8).
use std::process::ExitCode;
use tnoodle::{
    registry::{self, PuzzleRegistry},
    rng::Sha1Prng,
    scrambles::ScrambleOptions,
};

const USAGE: &str = "usage: tnoodle-cli <puzzle-key> [--seed S] [--count N] [--deterministic]\n       tnoodle-cli --list";

struct Args {
    key: String,
    seed: Option<String>,
    count: usize,
    deterministic: bool,
}

enum Command {
    List,
    Help,
    Scramble(Args),
}

fn parse(mut it: impl Iterator<Item = String>) -> Result<Command, String> {
    let mut key = None;
    let mut seed = None;
    let mut count = 1usize;
    let mut deterministic = false;
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--list" => return Ok(Command::List),
            "-h" | "--help" => return Ok(Command::Help),
            "--seed" => seed = Some(it.next().ok_or("--seed needs a value")?),
            "--count" => {
                let v = it.next().ok_or("--count needs a value")?;
                count = v.parse().map_err(|_| format!("invalid --count: {v}"))?;
            }
            "--deterministic" => deterministic = true,
            s if s.starts_with("--seed=") => seed = Some(s["--seed=".len()..].to_string()),
            s if s.starts_with("--count=") => {
                let v = &s["--count=".len()..];
                count = v.parse().map_err(|_| format!("invalid --count: {v}"))?;
            }
            s if s.starts_with('-') => return Err(format!("unknown option: {s}")),
            s => {
                if key.replace(s.to_string()).is_some() {
                    return Err("only one puzzle key may be given".into());
                }
            }
        }
    }
    let key = key.ok_or("missing puzzle key")?;
    Ok(Command::Scramble(Args {
        key,
        seed,
        count,
        deterministic,
    }))
}

fn run(args: Args) -> Result<(), String> {
    let puzzle = registry::get(&args.key).map_err(|e| e.to_string())?;
    let opts = ScrambleOptions {
        deterministic: args.deterministic,
    };
    let scrambles = match &args.seed {
        Some(seed) => puzzle
            .generate_seeded_scrambles_with(seed, args.count, &opts)
            .map_err(|e| e.to_string())?,
        None => {
            let mut r = Sha1Prng::from_entropy();
            (0..args.count)
                .map(|_| puzzle.generate_wca_scramble(&mut r, &opts))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?
        }
    };
    for s in scrambles {
        println!("{s}");
    }
    Ok(())
}

fn main() -> ExitCode {
    match parse(std::env::args().skip(1)) {
        Ok(Command::List) => {
            for p in PuzzleRegistry::ALL {
                match p.get() {
                    Ok(puzzle) => println!("{}\t{}", p.key(), puzzle.long_name()),
                    Err(_) => println!("{}\t(not yet ported)", p.key()),
                }
            }
            ExitCode::SUCCESS
        }
        Ok(Command::Help) => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Command::Scramble(args)) => match run(args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("tnoodle-cli: {e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("tnoodle-cli: {e}\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
