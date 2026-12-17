mod common;
use tnoodle::{
    registry::{self, PuzzleRegistry},
    rng::{JavaRandom, Sha1Prng},
    scrambles::*,
};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Counter {
    x: u8,
    y: u8,
    rotated: bool,
    weight: i32,
}
impl Counter {
    fn zero() -> Self {
        Self {
            x: 0,
            y: 0,
            rotated: false,
            weight: 1,
        }
    }
}
impl PuzzleState for Counter {
    fn java_hash_code(&self) -> i32 {
        self.x as i32 * 8 + self.y as i32 * 2 + i32::from(self.rotated)
    }
    fn solved_state(&self) -> Self {
        Self {
            weight: self.weight,
            ..Self::zero()
        }
    }
    fn normalized(&self) -> Self {
        Self {
            rotated: false,
            ..self.clone()
        }
    }
    fn move_cost(&self, m: &str) -> i32 {
        if m == "r" {
            0
        } else {
            self.weight
        }
    }
    fn successors_by_name(&self) -> Vec<(String, Self)> {
        let mut out = vec![];
        for (axis, label) in [(0, "A"), (1, "B")] {
            for i in 1..4 {
                let mut s = self.clone();
                if axis == 0 {
                    s.x = (s.x + i) % 4;
                } else {
                    s.y = (s.y + i) % 4;
                }
                out.push((format!("{label}{i}"), s));
            }
        }
        out.push((
            "alias".into(),
            Self {
                x: (self.x + 1) % 4,
                ..self.clone()
            },
        ));
        out.push((
            "r".into(),
            Self {
                rotated: !self.rotated,
                ..self.clone()
            },
        ));
        out
    }
}
struct Toy;
impl Puzzle for Toy {
    type State = Counter;
    fn short_name(&self) -> &str {
        "toy"
    }
    fn long_name(&self) -> &str {
        "Two counters"
    }
    fn solved_state(&self) -> Counter {
        Counter::zero()
    }
    fn random_move_count(&self) -> i32 {
        2
    }
}
#[test]
fn merging_cancellation_commuting_and_pop() {
    let mut b = AlgorithmBuilder::new(MergingMode::CanonicalizeMoves, Counter::zero());
    b.append_algorithm("A1 B1 A1").unwrap();
    assert_eq!(b.to_string(), "A2 B1");
    assert_eq!(b.get_total_cost(), 2);
    b.append_move("A2").unwrap();
    assert_eq!(b.to_string(), "B1");
    assert_eq!(b.pop_move(0).unwrap(), "B1");
    assert_eq!(b.to_string(), "");
    assert!(b.get_state().is_solved());
    assert_eq!(b.get_total_cost(), 0);
    assert!(b.pop_move(0).is_err());
}
#[test]
fn no_merging_still_detects_redundancy() {
    let mut b = AlgorithmBuilder::new(MergingMode::NoMerging, Counter::zero());
    b.append_algorithm("A1 A1").unwrap();
    assert_eq!(b.to_string(), "A1 A1");
    assert!(b.is_redundant("A1").unwrap());
    assert!(!b.is_redundant("B1").unwrap());
    assert!(b.is_redundant("r").unwrap());
    assert_eq!(b.get_total_cost(), 2);
    let old = b.get_state_and_generator();
    assert!(b.append_move("bad").is_err());
    assert_eq!(b.get_state_and_generator(), old);
    b.pop_move(0).unwrap();
    assert_eq!(b.to_string(), "A1");
}
#[test]
fn canonical_rotations_and_aliases() {
    let mut b = AlgorithmBuilder::new(MergingMode::CanonicalizeMoves, Counter::zero());
    assert!(matches!(b.append_move("r"), Err(Error::Invariant(_))));
    assert_eq!(b.to_string(), "");
    b.append_move("alias").unwrap();
    assert_eq!(b.to_string(), "A1");
    assert!(matches!(b.append_move("r"), Err(Error::Invariant(_))));
    assert_eq!(b.to_string(), "A1");
    b.append_move("A3").unwrap();
    assert!(b.get_state().is_solved());
    let s = Counter::zero();
    assert_eq!(s.canonical_moves_by_state().len(), 6);
    assert!(!s
        .scramble_successors()
        .iter()
        .any(|(m, _)| m == "alias" || m == "r"));
}
#[test]
fn whitespace_errors_and_partial_algorithms() {
    assert_eq!(split_algorithm(" \t\n"), Vec::<&str>::new());
    assert_eq!(split_algorithm(" A1\tB1  "), vec!["", "A1", "B1"]);
    assert_eq!(split_algorithm("A1\u{a0}B1"), vec!["A1\u{a0}B1"]);
    let error = Counter::zero().apply_algorithm("A1 bad").unwrap_err();
    assert!(matches!(error,Error::InvalidScramble{algorithm,..} if algorithm=="A1 bad"));
    let mut b = AlgorithmBuilder::new(MergingMode::NoMerging, Counter::zero());
    assert!(b.append_algorithm("A1 bad B1").is_err());
    assert_eq!(b.to_string(), "A1");
}
#[test]
fn solve_all_states_and_bounds() {
    for weight in [1, 2, 3] {
        for x in 0..4 {
            for y in 0..4 {
                let s = Counter {
                    x,
                    y,
                    weight,
                    rotated: true,
                };
                let distance = (i32::from(x != 0) + i32::from(y != 0)) * weight;
                for n in -1..=7 {
                    let solution = solve_in(&s, n).unwrap();
                    assert_eq!(
                        solution.is_some(),
                        distance == 0 || distance <= n,
                        "state {s:?}, bound {n}"
                    );
                    if let Some(solution) = solution {
                        assert!(s.apply_algorithm(&solution).unwrap().is_solved());
                        let mut b = AlgorithmBuilder::new(MergingMode::NoMerging, s.clone());
                        b.append_algorithm(&solution).unwrap();
                        assert!(b.get_total_cost() <= n || distance == 0);
                    }
                }
            }
        }
    }
}
#[test]
fn random_moves_and_seeded_batches() {
    let p: &dyn DynPuzzle = &Toy;
    let opts = ScrambleOptions {
        deterministic: true,
    };
    let actual = p.generate_seeded_scrambles_with("é", 30, &opts).unwrap();
    let mut r = Sha1Prng::seeded("é".as_bytes());
    for scramble in &actual {
        assert_eq!(*scramble, p.generate_wca_scramble(&mut r, &opts).unwrap());
        let state = Counter::zero().apply_algorithm(scramble).unwrap();
        assert!(solve_in(&state, 1).unwrap().is_none());
        assert_eq!(split_algorithm(scramble).len(), 2);
    }
    assert_eq!(
        actual[0],
        p.generate_seeded_scramble_with("é", &opts).unwrap()
    );
    assert_eq!(
        p.generate_seeded_scrambles("x", 0).unwrap(),
        Vec::<String>::new()
    );
}
struct Zeros(Vec<i32>);
impl JavaRandom for Zeros {
    fn next(&mut self, _: u32) -> i32 {
        0
    }
    fn next_int_bound(&mut self, bound: i32) -> i32 {
        self.0.push(bound);
        0
    }
}
#[test]
fn reservoir_consumes_every_bound_in_order() {
    let mut r = Zeros(vec![]);
    assert_eq!(choose(&mut r, ["a", "b", "c"]), Some("c"));
    assert_eq!(r.0, vec![1, 2, 3]);
    assert_eq!(choose(&mut r, Vec::<u8>::new()), None);
    let out = Toy
        .generate_random_moves(&mut r, &ScrambleOptions::default())
        .unwrap();
    assert_eq!(split_algorithm(&out.generator).len(), 2);
    assert!(solve_in(&out.state, 1).unwrap().is_none());
}
#[test]
fn registry_and_fixture_loader() {
    assert_eq!(PuzzleRegistry::ALL.len(), 17);
    for p in PuzzleRegistry::ALL {
        if matches!(
            p,
            PuzzleRegistry::Two
                | PuzzleRegistry::Three
                | PuzzleRegistry::Four
                | PuzzleRegistry::FourNi
                | PuzzleRegistry::FourFast
                | PuzzleRegistry::ThreeNi
                | PuzzleRegistry::ThreeFm
                | PuzzleRegistry::Five
                | PuzzleRegistry::Six
                | PuzzleRegistry::Seven
                | PuzzleRegistry::FiveNi
                | PuzzleRegistry::Pyram
                | PuzzleRegistry::Skewb
                | PuzzleRegistry::Minx
                | PuzzleRegistry::Sq1
                | PuzzleRegistry::Clock
                | PuzzleRegistry::Fto
        ) {
            assert!(registry::get(p.key()).is_ok());
            continue;
        }
        assert!(matches!(
            registry::get(p.key()),
            Err(Error::NotYetPorted(_))
        ));
    }
    assert!(matches!(registry::get("bad"), Err(Error::UnknownPuzzle(_))));
    for set in [
        common::FixtureSet::Deterministic,
        common::FixtureSet::Upstream,
    ] {
        let f = common::load("222", set);
        assert_eq!(f.registry, "TWO");
        assert_eq!(f.seeded.len(), 200);
        assert_eq!(f.batch.scrambles.len(), 5);
        assert_eq!(f.svg.len(), 3);
    }
}
#[test]
fn clock_and_java_string_order() {
    let mut c = VirtualClock::default();
    c.tick();
    c.tick();
    assert_eq!(c.elapsed_millis(), 2);
    assert!(!ScrambleOptions::default().deterministic);
    assert_eq!(java_string_hash("Aa"), java_string_hash("BB"));
    // UTF-16 D83E DD80: 0xD83E * 31 + 0xDD80.
    assert_eq!(java_string_hash("🦀"), 1772802);
    let entries = vec![("R".into(), 0), ("U".into(), 1), ("F".into(), 2)];
    assert_eq!(
        java_string_map_order(entries)
            .iter()
            .map(|(k, _)| k.as_str())
            .collect::<Vec<_>>(),
        vec!["R", "U", "F"]
    );
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Permutation([u8; 3]);
impl PuzzleState for Permutation {
    fn java_hash_code(&self) -> i32 {
        self.0.iter().fold(1, |h, v| h * 31 + *v as i32)
    }
    fn solved_state(&self) -> Self {
        Self([0, 1, 2])
    }
    fn successors_by_name(&self) -> Vec<(String, Self)> {
        [("L", 0), ("R", 1)]
            .into_iter()
            .map(|(m, i)| {
                let mut s = self.clone();
                s.0.swap(i, i + 1);
                (m.into(), s)
            })
            .collect()
    }
}
#[test]
fn noncommuting_moves_stop_merge_search() {
    let solved = Permutation([0, 1, 2]);
    let mut ab = AlgorithmBuilder::new(MergingMode::CanonicalizeMoves, solved.clone());
    ab.append_algorithm("L R L").unwrap();
    assert_eq!(ab.to_string(), "L R L");
    assert!(!solved.moves_commute("L", "R"));
    assert!(!solved.moves_commute("bad", "R"));
    for values in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let state = Permutation(values);
        let inversions = (0..3)
            .map(|i| (i + 1..3).filter(|&j| values[i] > values[j]).count())
            .sum::<usize>();
        for n in 0..=4 {
            let solution = solve_in(&state, n).unwrap();
            assert_eq!(solution.is_some(), inversions <= n as usize);
            if let Some(s) = solution {
                assert!(state.apply_algorithm(&s).unwrap().is_solved());
            }
        }
    }
}

struct RetryPuzzle(std::cell::Cell<usize>);
impl Puzzle for RetryPuzzle {
    type State = Counter;
    fn short_name(&self) -> &str {
        "retry"
    }
    fn long_name(&self) -> &str {
        "Retry test"
    }
    fn random_move_count(&self) -> i32 {
        2
    }
    fn solved_state(&self) -> Counter {
        Counter::zero()
    }
    fn generate_random_moves(
        &self,
        r: &mut dyn JavaRandom,
        opts: &ScrambleOptions,
    ) -> Result<PuzzleStateAndGenerator<Counter>, Error> {
        assert!(opts.deterministic);
        r.next_int();
        let calls = self.0.get();
        self.0.set(calls + 1);
        let generator = if calls == 0 { "A1" } else { "A1 B1" };
        Ok(PuzzleStateAndGenerator {
            state: Counter::zero().apply_algorithm(generator)?,
            generator: generator.into(),
        })
    }
}
#[test]
fn wca_retries_with_same_rng_and_options() {
    let p = RetryPuzzle(std::cell::Cell::new(0));
    let mut r = Sha1Prng::seeded(b"retry");
    let mut expected = r.clone();
    expected.next_int();
    expected.next_int();
    assert_eq!(
        Puzzle::generate_wca_scramble(
            &p,
            &mut r,
            &ScrambleOptions {
                deterministic: true
            }
        )
        .unwrap(),
        "A1 B1"
    );
    assert_eq!(p.0.get(), 2);
    assert_eq!(r.next_long(), expected.next_long());
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct DeadEnd(bool);
impl PuzzleState for DeadEnd {
    fn java_hash_code(&self) -> i32 {
        i32::from(self.0)
    }
    fn solved_state(&self) -> Self {
        Self(false)
    }
    fn successors_by_name(&self) -> Vec<(String, Self)> {
        vec![]
    }
}
struct DeadPuzzle;
impl Puzzle for DeadPuzzle {
    type State = DeadEnd;
    fn short_name(&self) -> &str {
        "dead"
    }
    fn long_name(&self) -> &str {
        "Dead end"
    }
    fn random_move_count(&self) -> i32 {
        1
    }
    fn solved_state(&self) -> DeadEnd {
        DeadEnd(false)
    }
}
#[test]
fn exhausted_successors_and_disconnected_solver() {
    assert_eq!(solve_in(&DeadEnd(true), 4).unwrap(), None);
    assert_eq!(
        DeadPuzzle.generate_random_moves(&mut Zeros(vec![]), &ScrambleOptions::default()),
        Err(Error::NoScrambleSuccessor)
    );
}

#[test]
fn java_map_collision_chain_survives_resize() {
    // These have equal Java hashes; a chain must retain insertion order.
    let entries = vec![("BB".to_owned(), 0), ("Aa".to_owned(), 1)];
    assert_eq!(
        java_string_map_order(entries)
            .iter()
            .map(|(_, v)| *v)
            .collect::<Vec<_>>(),
        vec![0, 1]
    );
    let entries: Vec<_> = (0..40).map(|i| (format!("m{i}"), i)).collect();
    let ordered = java_string_map_order(entries);
    let buckets: Vec<_> = ordered
        .iter()
        .map(|(k, _)| {
            let h = java_string_hash(k) as u32;
            (h ^ (h >> 16)) & 63
        })
        .collect();
    assert!(buckets.windows(2).all(|w| w[0] <= w[1]));
}
