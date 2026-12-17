//! Multi-thread tests: scrambles for every registry puzzle generated from
//! many threads at once. Results must be valid, seeded results identical to
//! single-thread results, and nothing may panic or deadlock (in particular
//! the lazily built 444 threephase / fto3phase / min2phase / sq12phase
//! tables, which several threads request at the same moment here).
//!
//! The tests in this file share one process (other test files run in their
//! own). libtest starts tests in name order, so `cold_start_all_puzzles`
//! starts first and its 51 threads, released together by a barrier, race the
//! other tests to build the solver tables from cold.
mod support;
use std::{
    collections::HashMap,
    sync::Barrier,
    thread::{Scope, ScopedJoinHandle},
};
use support::{for_each_puzzle, needs_deterministic, Visit};
use tnoodle::scrambles::{DynPuzzle, Puzzle, PuzzleState, ScrambleOptions};

const THREADS_PER_PUZZLE: usize = 3;

/// Scrambles per thread (fewer for the slow random-state solvers).
fn count(key: &str) -> usize {
    match key {
        "444" | "444ni" => 2,
        "fto" => 3,
        "333" | "333ni" | "333fm" | "sq1" => 5,
        _ => 10,
    }
}

fn opts(key: &str) -> ScrambleOptions {
    ScrambleOptions {
        deterministic: needs_deterministic(key),
    }
}

/// Seeded scrambles for `seeds` on `puzzle`, each checked to apply.
fn generate<P: Puzzle>(key: &str, puzzle: &P, seeds: &[String]) -> Vec<String> {
    let solved = puzzle.solved_state();
    seeds
        .iter()
        .map(|seed| {
            let scramble =
                DynPuzzle::generate_seeded_scramble_with(puzzle, seed, &opts(key)).unwrap();
            solved
                .apply_algorithm(&scramble)
                .unwrap_or_else(|e| panic!("{key}: {scramble}: {e}"));
            scramble
        })
        .collect()
}

fn seeds(key: &str, prefix: &str) -> Vec<String> {
    (0..count(key))
        .map(|i| format!("{prefix}-{key}-{i}"))
        .collect()
}

/// Single-thread reference: a fresh instance, seeds in order.
struct Reference {
    prefix: &'static str,
    out: HashMap<&'static str, Vec<String>>,
}
impl Visit for Reference {
    fn visit<P: Puzzle + Send + Sync + 'static>(&mut self, key: &'static str, make: fn() -> P) {
        let scrambles = generate(key, &make(), &seeds(key, self.prefix));
        self.out.insert(key, scrambles);
    }
}
fn reference(prefix: &'static str) -> HashMap<&'static str, Vec<String>> {
    let mut r = Reference {
        prefix,
        out: HashMap::new(),
    };
    for_each_puzzle(&mut r);
    r.out
}

/// Every puzzle at once: THREADS_PER_PUZZLE threads per puzzle, each with a
/// fresh instance and the same seed list, all released by one barrier.
struct ColdStart<'scope, 'env> {
    scope: &'scope Scope<'scope, 'env>,
    barrier: &'env Barrier,
    handles: Vec<(&'static str, ScopedJoinHandle<'scope, Vec<String>>)>,
}
impl<'scope, 'env> Visit for ColdStart<'scope, 'env> {
    fn visit<P: Puzzle + Send + Sync + 'static>(&mut self, key: &'static str, make: fn() -> P) {
        for _ in 0..THREADS_PER_PUZZLE {
            let barrier = self.barrier;
            let handle = self.scope.spawn(move || {
                let puzzle = make();
                barrier.wait();
                generate(key, &puzzle, &seeds(key, "threads-cold"))
            });
            self.handles.push((key, handle));
        }
    }
}

#[test]
fn cold_start_all_puzzles() {
    support::assert_covers_registry();
    let barrier = Barrier::new(17 * THREADS_PER_PUZZLE);
    let results: Vec<(&str, Vec<String>)> = std::thread::scope(|scope| {
        let mut spawner = ColdStart {
            scope,
            barrier: &barrier,
            handles: vec![],
        };
        for_each_puzzle(&mut spawner);
        spawner
            .handles
            .into_iter()
            .map(|(key, h)| (key, h.join().unwrap_or_else(|_| panic!("{key} panicked"))))
            .collect()
    });
    let expected = reference("threads-cold");
    for (key, scrambles) in results {
        assert_eq!(scrambles, expected[key], "{key}: threaded != single-thread");
    }
}

/// Several threads share ONE puzzle instance, each with its own seeds.
/// Stateless puzzles must give exactly the single-thread result per seed;
/// 444/444ni keep threephase state per instance (A12), so their output
/// depends on the interleaving and is only checked for validity.
struct Shared;
impl Visit for Shared {
    fn visit<P: Puzzle + Send + Sync + 'static>(&mut self, key: &'static str, make: fn() -> P) {
        let stateful = matches!(key, "444" | "444ni");
        let shared = make();
        let prefixes = ["shared-a", "shared-b", "shared-c"];
        let threaded: Vec<Vec<String>> = std::thread::scope(|scope| {
            let handles: Vec<_> = prefixes
                .iter()
                .map(|prefix| {
                    let shared = &shared;
                    scope.spawn(move || generate(key, shared, &seeds(key, prefix)))
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().unwrap_or_else(|_| panic!("{key} panicked")))
                .collect()
        });
        for (prefix, scrambles) in prefixes.iter().zip(threaded) {
            assert_eq!(scrambles.len(), count(key));
            if !stateful {
                // Per seed, on fresh single-thread instances.
                for (seed, scramble) in seeds(key, prefix).iter().zip(&scrambles) {
                    let single = generate(key, &make(), std::slice::from_ref(seed));
                    assert_eq!(&single[0], scramble, "{key} {seed}");
                }
            }
        }
    }
}

#[test]
fn shared_instance_many_threads() {
    for_each_puzzle(&mut Shared);
}

/// The registry's boxed puzzles are created per thread (`registry::get`),
/// as the CLI and wasm bindings do; results match the single-thread run.
#[test]
fn registry_get_per_thread() {
    let expected = reference("threads-registry");
    let keys: Vec<&str> = tnoodle::registry::PuzzleRegistry::ALL
        .iter()
        .map(|p| p.key())
        .collect();
    let results: Vec<(&str, Vec<String>)> = std::thread::scope(|scope| {
        let handles: Vec<_> = keys
            .iter()
            .map(|&key| {
                scope.spawn(move || {
                    let puzzle = tnoodle::registry::get(key).unwrap();
                    let scrambles: Vec<String> = seeds(key, "threads-registry")
                        .iter()
                        .map(|seed| {
                            puzzle
                                .generate_seeded_scramble_with(seed, &opts(key))
                                .unwrap()
                        })
                        .collect();
                    (key, scrambles)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for (key, scrambles) in results {
        assert_eq!(scrambles, expected[key], "{key}");
    }
}
