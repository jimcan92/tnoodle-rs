//! Puzzle.java:solveIn, bidirectional cost buckets, alternating equal fringes.
use super::{AlgorithmBuilder, Error, MergingMode, PuzzleState};
use std::collections::{BTreeMap, HashMap};

struct Fringe<S> {
    buckets: BTreeMap<i32, Vec<S>>,
}
impl<S> Fringe<S> {
    fn new(state: S) -> Self {
        Self {
            buckets: BTreeMap::from([(0, vec![state])]),
        }
    }
    fn min(&self) -> Option<i32> {
        self.buckets.first_key_value().map(|(k, _)| *k)
    }
    fn push(&mut self, state: S, cost: i32) {
        self.buckets.entry(cost).or_default().push(state);
    }
    fn pop(&mut self) -> S {
        let mut first = self.buckets.first_entry().unwrap();
        let state = first.get_mut().pop().unwrap();
        if first.get().is_empty() {
            first.remove();
        }
        state
    }
}

/// Generic fringe solver. Like upstream, requires reversible canonical moves,
/// nonnegative costs and normalization compatible with moves. Solution choice
/// may differ from Java HashMap order; existence is identical.
pub fn solve_in<S: PuzzleState>(ps: &S, n: i32) -> Result<Option<String>, Error> {
    if ps.is_solved() {
        return Ok(Some(String::new()));
    }
    if n < 0 {
        return Ok(None);
    }
    let solved = ps.solved_state().normalized();
    let scrambled = ps.normalized();
    let mut seen_solved = HashMap::from([(solved.clone(), 0i32)]);
    let mut seen_scrambled = HashMap::from([(scrambled.clone(), 0i32)]);
    let mut fringe_solved = Fringe::new(solved);
    let mut fringe_scrambled = Fringe::new(scrambled);
    let mut best_cost = i64::from(n) + 1;
    let mut best = None;
    let mut ties = 0;
    let (mut min_solved, mut min_scrambled) = (-1, -1);
    while fringe_solved.min().is_some() || fringe_scrambled.min().is_some() {
        if let Some(v) = fringe_solved.min() {
            min_solved = v;
        }
        if let Some(v) = fringe_scrambled.min() {
            min_scrambled = v;
        }
        let extend_solved = match (fringe_solved.min(), fringe_scrambled.min()) {
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (Some(a), Some(b)) if a == b => {
                ties += 1;
                ties % 2 == 1
            }
            (Some(a), Some(b)) => a < b,
            _ => unreachable!(),
        };
        let (seen, fringe, comparing, min_comparing) = if extend_solved {
            (
                &mut seen_solved,
                &mut fringe_solved,
                &seen_scrambled,
                min_scrambled,
            )
        } else {
            (
                &mut seen_scrambled,
                &mut fringe_scrambled,
                &seen_solved,
                min_solved,
            )
        };
        let node = fringe.pop();
        let distance = seen[&node];
        if let Some(other) = comparing.get(&node) {
            let cost = i64::from(*other) + i64::from(distance);
            if cost < best_cost {
                best_cost = cost;
                best = Some(node);
            }
            continue;
        }
        if i64::from(distance) + i64::from(min_comparing) >= best_cost
            || i64::from(distance) >= (i64::from(n) + 1) / 2
        {
            continue;
        }
        for (next, m) in node.canonical_moves_by_state() {
            let cost = node.move_cost(&m);
            if cost < 0 {
                return Err(Error::Invariant("negative move cost".into()));
            }
            let next_distance = distance
                .checked_add(cost)
                .ok_or_else(|| Error::Invariant("move cost overflow".into()))?;
            let next = next.normalized();
            if seen.get(&next).is_some_and(|old| next_distance >= *old) {
                continue;
            }
            fringe.push(next.clone(), next_distance);
            seen.insert(next, next_distance);
        }
    }
    let Some(intersection) = best else {
        return Ok(None);
    };
    // Java reconstructs through decreasing distance maps. Record a sparse
    // chain instead of indexing an array by cost (supports costs > 1).
    let mut chain = vec![intersection.clone()];
    let mut state = intersection.clone();
    let mut distance = seen_scrambled[&state];
    while distance > 0 {
        let next = descending(&state, &seen_scrambled, distance)?;
        state = next;
        distance = seen_scrambled[&state];
        chain.push(state.clone());
    }
    chain.reverse();
    let mut solution = AlgorithmBuilder::new(MergingMode::CanonicalizeMoves, ps.clone());
    state = ps.clone();
    for target in chain.iter().skip(1) {
        let (next, m) = state
            .canonical_moves_by_state()
            .into_iter()
            .find(|(s, _)| s.equals_normalized(target))
            .ok_or_else(|| Error::Invariant("cannot reverse scrambled search path".into()))?;
        solution.append_move(&m)?;
        state = next;
    }
    distance = seen_solved[&state.normalized()];
    while distance > 0 {
        let (next, m) = state
            .canonical_moves_by_state()
            .into_iter()
            .find(|(s, _)| {
                seen_solved
                    .get(&s.normalized())
                    .is_some_and(|d| *d < distance)
            })
            .ok_or_else(|| Error::Invariant("cannot reconstruct solved search path".into()))?;
        distance = seen_solved[&next.normalized()];
        state = next;
        solution.append_move(&m)?;
    }
    Ok(Some(solution.to_string()))
}
fn descending<S: PuzzleState>(
    state: &S,
    seen: &HashMap<S, i32>,
    distance: i32,
) -> Result<S, Error> {
    state
        .canonical_moves_by_state()
        .into_iter()
        .map(|(s, _)| s.normalized())
        .find(|s| seen.get(s).is_some_and(|d| *d < distance))
        .ok_or_else(|| Error::Invariant("cannot reconstruct scrambled search path".into()))
}
