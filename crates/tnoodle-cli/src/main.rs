//! tnoodle-cli: print WCA scrambles from tnoodle-rs.
//!
//! Usage:
//!   tnoodle-cli <puzzle-key> [--seed S] [--count N] [--deterministic] [--svg]
//!   tnoodle-cli 333mbf --cubes N [--attempts A] [--seed S] [--deterministic]
//!   tnoodle-cli --list
//!
//! With `--seed`, the scrambles equal TNoodle's
//! `generateSeededScrambles(seed, count)` (one shared seeded RNG). Without it,
//! fresh OS entropy is used. `--deterministic` selects the reproducible
//! virtual-clock / fixed-solver-RNG mode (see PROGRESS.md A8).
//!
//! `--svg` prints each scramble followed by its SVG drawing on the next lines
//! (TNoodle's `drawScramble(scramble, null)`, default colour scheme); every
//! puzzle key is drawable.
//!
//! `333mbf` prints `--attempts` multi-blind attempts (default 1) separated by
//! a blank line, one 333ni scramble per cube line (PROGRESS.md A13).
use std::process::ExitCode;
use tnoodle::{
    multi_bld::{generate_multi_bld, generate_seeded_multi_bld},
    registry::{self, PuzzleRegistry},
    rng::Sha1Prng,
    scrambles::ScrambleOptions,
};

const USAGE: &str = "usage: tnoodle-cli <puzzle-key> [--seed S] [--count N] [--deterministic] [--svg]\n       tnoodle-cli 333mbf --cubes N [--attempts A] [--seed S] [--deterministic]\n       tnoodle-cli --list";
const MBLD_KEY: &str = "333mbf";

struct Args {
    key: String,
    seed: Option<String>,
    count: usize,
    deterministic: bool,
    svg: bool,
    cubes: Option<usize>,
    attempts: Option<usize>,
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
    let mut svg = false;
    let mut cubes = None;
    let mut attempts = None;
    let number = |flag: &str, v: &str| -> Result<usize, String> {
        v.parse().map_err(|_| format!("invalid {flag}: {v}"))
    };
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
            "--svg" => svg = true,
            "--cubes" => {
                cubes = Some(number(
                    "--cubes",
                    &it.next().ok_or("--cubes needs a value")?,
                )?)
            }
            "--attempts" => {
                let v = it.next().ok_or("--attempts needs a value")?;
                attempts = Some(number("--attempts", &v)?);
            }
            s if s.starts_with("--cubes=") => {
                cubes = Some(number("--cubes", &s["--cubes=".len()..])?)
            }
            s if s.starts_with("--attempts=") => {
                attempts = Some(number("--attempts", &s["--attempts=".len()..])?);
            }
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
    if key == MBLD_KEY {
        if cubes.is_none() {
            return Err(format!("{MBLD_KEY} needs --cubes N"));
        }
        if svg {
            return Err(format!("--svg does not apply to {MBLD_KEY}"));
        }
    } else if cubes.is_some() || attempts.is_some() {
        return Err(format!("--cubes/--attempts only apply to {MBLD_KEY}"));
    }
    Ok(Command::Scramble(Args {
        key,
        seed,
        count,
        deterministic,
        svg,
        cubes,
        attempts,
    }))
}

fn run_mbld(args: &Args, cubes: usize) -> Result<(), String> {
    let opts = ScrambleOptions {
        deterministic: args.deterministic,
    };
    let attempts = args.attempts.unwrap_or(1);
    let result = match &args.seed {
        Some(seed) => generate_seeded_multi_bld(seed, attempts, cubes, &opts),
        None => generate_multi_bld(
            attempts,
            cubes,
            &mut Sha1Prng::try_from_entropy().map_err(|e| e.to_string())?,
            &opts,
        ),
    };
    let attempts = result.map_err(|e| e.to_string())?;
    println!("{}", attempts.join("\n\n"));
    Ok(())
}

fn run(args: Args) -> Result<(), String> {
    if let Some(cubes) = args.cubes {
        return run_mbld(&args, cubes);
    }
    let puzzle = registry::get(&args.key).map_err(|e| e.to_string())?;
    let opts = ScrambleOptions {
        deterministic: args.deterministic,
    };
    let scrambles = match &args.seed {
        Some(seed) => puzzle
            .generate_seeded_scrambles_with(seed, args.count, &opts)
            .map_err(|e| e.to_string())?,
        None => {
            let mut r = Sha1Prng::try_from_entropy().map_err(|e| e.to_string())?;
            (0..args.count)
                .map(|_| puzzle.generate_wca_scramble(&mut r, &opts))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?
        }
    };
    for s in scrambles {
        println!("{s}");
        if args.svg {
            println!(
                "{}",
                puzzle.draw_scramble_svg(&s).map_err(|e| e.to_string())?
            );
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|s| {
            s.into_string()
                .map_err(|_| "arguments must be valid UTF-8".to_string())
        })
        .collect::<Result<Vec<_>, _>>();
    match args.and_then(|args| parse(args.into_iter())) {
        Ok(Command::List) => {
            for p in PuzzleRegistry::ALL {
                match p.get() {
                    Ok(puzzle) => println!("{}\t{}", p.key(), puzzle.long_name()),
                    Err(_) => println!("{}\t(not yet ported)", p.key()),
                }
            }
            println!("{MBLD_KEY}\t3x3x3 multiple blindfolded (needs --cubes N)");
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
