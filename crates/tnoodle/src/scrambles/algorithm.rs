//! Port of scrambles/AlgorithmBuilder.java (the two implemented merging modes).
use super::{Error, PuzzleState, PuzzleStateAndGenerator};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergingMode {
    NoMerging,
    CanonicalizeMoves,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexAndMove {
    pub index: usize,
    pub move_name: Option<String>,
}

/// Java trim + String.split("\\s+"): leading whitespace creates an empty
/// first token, trailing empty tokens are discarded; regex whitespace is ASCII.
pub fn split_algorithm(algorithm: &str) -> Vec<&str> {
    if algorithm.trim_matches(|c: char| c <= '\u{20}').is_empty() {
        return vec![];
    }
    let whitespace = |c: char| matches!(c, ' ' | '\t' | '\n' | '\u{b}' | '\u{c}' | '\r');
    let mut result = Vec::new();
    if algorithm.starts_with(whitespace) {
        result.push("");
    }
    result.extend(algorithm.split(whitespace).filter(|s| !s.is_empty()));
    result
}

#[derive(Clone, Debug)]
pub struct AlgorithmBuilder<S> {
    moves: Vec<String>,
    states: Vec<S>,
    original_state: S,
    un_normalized_state: S,
    total_cost: i32,
    merging_mode: MergingMode,
}
impl<S: PuzzleState> AlgorithmBuilder<S> {
    pub fn new(merging_mode: MergingMode, original_state: S) -> Self {
        Self {
            moves: vec![],
            states: vec![original_state.clone()],
            un_normalized_state: original_state.clone(),
            original_state,
            total_cost: 0,
            merging_mode,
        }
    }
    pub fn get_state(&self) -> &S {
        self.states.last().unwrap()
    }
    pub fn get_total_cost(&self) -> i32 {
        self.total_cost
    }
    pub fn get_state_and_generator(&self) -> PuzzleStateAndGenerator<S> {
        PuzzleStateAndGenerator {
            state: self.get_state().clone(),
            generator: self.to_string(),
        }
    }
    pub fn is_redundant(&self, m: &str) -> Result<bool, Error> {
        let best = self.find_best_index_for_move(m, MergingMode::CanonicalizeMoves)?;
        Ok(best.index < self.moves.len() || best.move_name.is_none())
    }
    pub fn find_best_index_for_move(
        &self,
        m: &str,
        mode: MergingMode,
    ) -> Result<IndexAndMove, Error> {
        if mode == MergingMode::NoMerging {
            return Ok(IndexAndMove {
                index: self.moves.len(),
                move_name: Some(m.into()),
            });
        }
        let new_state = self.un_normalized_state.apply(m)?;
        if new_state.equals_normalized(&self.un_normalized_state) {
            return Ok(IndexAndMove {
                index: 0,
                move_name: None,
            });
        }
        let canonical = self
            .get_state()
            .canonical_moves_by_state()
            .into_iter()
            .find(|(s, _)| s.equals_normalized(&new_state))
            .map(|(_, m)| m)
            .ok_or_else(|| {
                Error::Invariant("no canonical successor matches the original move".into())
            })?;
        for i in (0..self.moves.len()).rev() {
            let before = &self.states[i];
            if !before.moves_commute(&self.moves[i], &canonical) {
                break;
            }
            let after = self.states[i + 1].apply(&canonical)?;
            if before.equals_normalized(&after) {
                return Ok(IndexAndMove {
                    index: i,
                    move_name: None,
                });
            }
            if let Some((_, m)) = before
                .canonical_moves_by_state()
                .into_iter()
                .find(|(s, _)| s.equals_normalized(&after))
            {
                return Ok(IndexAndMove {
                    index: i,
                    move_name: Some(m),
                });
            }
        }
        Ok(IndexAndMove {
            index: self.moves.len(),
            move_name: Some(canonical),
        })
    }
    /// Invalid moves leave this builder unchanged (Rust error-handling guarantee).
    pub fn append_move(&mut self, m: &str) -> Result<(), Error> {
        let new_original = self.un_normalized_state.apply(m)?;
        let best = self.find_best_index_for_move(m, self.merging_mode)?;
        // Java mishandles a pure rotation here (deletes the first move or
        // appends null). Surface the failed invariant without corrupting state.
        if self.merging_mode == MergingMode::CanonicalizeMoves
            && new_original.equals_normalized(&self.un_normalized_state)
        {
            return Err(Error::Invariant(
                "upstream canonical appendMove cannot append a pure rotation".into(),
            ));
        }
        let mut moves = self.moves.clone();
        let old_cost = if best.index < moves.len() {
            self.states[best.index].move_cost(&moves[best.index])
        } else {
            0
        };
        let new_cost = best
            .move_name
            .as_ref()
            .map_or(0, |m| self.states[best.index].move_cost(m));
        if best.index < moves.len() {
            if let Some(m) = best.move_name {
                moves[best.index] = m;
            } else {
                moves.remove(best.index);
            }
        } else if let Some(m) = best.move_name {
            moves.push(m);
        }
        let mut states = self.states[..=best.index].to_vec();
        for m in &moves[best.index..] {
            states.push(states.last().unwrap().apply(m)?);
        }
        if !new_original.equals_normalized(states.last().unwrap()) {
            return Err(Error::Invariant("builder normalization mismatch".into()));
        }
        self.moves = moves;
        self.states = states;
        self.un_normalized_state = new_original;
        self.total_cost += new_cost - old_cost;
        Ok(())
    }
    pub fn append_algorithm(&mut self, algorithm: &str) -> Result<(), Error> {
        for m in split_algorithm(algorithm) {
            self.append_move(m)?;
        }
        Ok(())
    }
    pub fn append_algorithms(&mut self, algorithms: &[&str]) -> Result<(), Error> {
        for a in algorithms {
            self.append_algorithm(a)?;
        }
        Ok(())
    }
    pub fn pop_move(&mut self, index: usize) -> Result<String, Error> {
        if index >= self.moves.len() {
            return Err(Error::Invariant("pop_move index out of bounds".into()));
        }
        let mut moves = self.moves.clone();
        let popped = moves.remove(index);
        let mut replacement = Self::new(self.merging_mode, self.original_state.clone());
        for m in moves {
            replacement.append_move(&m)?;
        }
        *self = replacement;
        Ok(popped)
    }
}
impl<S> fmt::Display for AlgorithmBuilder<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.moves.join(" "))
    }
}
