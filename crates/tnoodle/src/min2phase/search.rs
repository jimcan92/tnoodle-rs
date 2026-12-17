//! Port of cs/min2phase/Search.java with the SearchWCA.java overrides merged
//! in (axis restrictions, wall-clock limits, WCA move notation).
//!
//! Only the non-optimal search path is ported (`OPTIMAL_SOLUTION` /
//! `searchopt` / `next()` are not used by TNoodle). A fresh search state is
//! used per `solution()` call; the Java instance fields that survive between
//! calls (move buffers, `valid1`) are always rewritten before being read.
use super::coord_cube::{
    get_pruning, tables, CoordCube, Tables, COMB_CONJ_W, MPERM_CONJ_W, N_COMB, N_MPERM, PERM_MOVE_W,
};
use super::cubie_cube::{corn_mult, edge_mult, esym2csym, sym_data, CubieCube, SymData, URF_MOVE};
use super::util::{jshr, to_cubie_cube, CKMV2BIT, STD2UD, UD2STD};
use crate::scrambles::{Clock, VirtualClock};

pub const USE_SEPARATOR: i32 = 0x1;
pub const INVERSE_SOLUTION: i32 = 0x2;
pub const APPEND_LENGTH: i32 = 0x4;

const MAX_PRE_MOVES: i32 = 20;
const MIN_P1LENGTH_PRE: i32 = 7;
const MAX_DEPTH2: i32 = 12;

const MOVE2STR: [&str; 18] = [
    "U", "U2", "U'", "R", "R2", "R'", "F", "F2", "F'", "D", "D2", "D'", "L", "L2", "L'", "B", "B2",
    "B'",
];

/// Real milliseconds since construction (System.currentTimeMillis() - startTime).
#[cfg(not(target_arch = "wasm32"))]
pub use crate::host::NativeClock;

/// Initialise all min2phase tables now (Search.init()).
pub fn init() {
    tables();
}

/// SearchWCA.solution(facelets, maxDepth, probeMax, probeMin, verbose, first, last)
/// using wall-clock time (or, in deterministic mode, the virtual clock of
/// harness/patches/01-min2phase-virtual-clock.patch: one tick per initPhase2Pre).
/// Returns the solution string or Java's "Error N" text; `Err` only when a
/// non-deterministic search has no wall clock (wasm32 without
/// [`crate::host::set_millis_clock`]).
#[allow(clippy::too_many_arguments)]
pub fn solution_wca(
    facelets: &str,
    max_depth: i32,
    probe_max: i64,
    probe_min: i64,
    verbose: i32,
    first_axis: Option<&str>,
    last_axis: Option<&str>,
    deterministic: bool,
) -> Result<String, crate::scrambles::Error> {
    // Java calls init() before reading the clock; build tables first so the
    // table build time is not charged to the search.
    init();
    if deterministic {
        return Ok(solution_with_clock(
            facelets,
            max_depth,
            probe_max,
            probe_min,
            verbose,
            first_axis,
            last_axis,
            &mut VirtualClock::default(),
        ));
    }
    let mut clock = crate::host::real_clock()?;
    Ok(solution_with_clock(
        facelets,
        max_depth,
        probe_max,
        probe_min,
        verbose,
        first_axis,
        last_axis,
        clock.as_mut(),
    ))
}

fn str2axis(s: &str) -> Option<i32> {
    MOVE2STR
        .iter()
        .position(|&m| m == s)
        .map(|i| i as i32 / 3 % 3)
}

/// As [`solution_wca`] with a caller-supplied clock. The clock must read zero
/// elapsed time when passed in (SearchWCA resets `startTime` at this point).
/// The time check is `clock.tick(); clock.elapsed_millis() >= limit`.
#[allow(clippy::too_many_arguments)]
pub fn solution_with_clock(
    facelets: &str,
    max_depth: i32,
    probe_max: i64,
    probe_min: i64,
    verbose: i32,
    first_axis: Option<&str>,
    last_axis: Option<&str>,
    clock: &mut dyn Clock,
) -> String {
    let mut first_move_filter = [0i32; 6];
    let mut last_move_filter = [0i32; 6];
    let mut is_axis_restricted = false;
    if let Some(f) = first_axis {
        let Some(axis) = str2axis(f) else {
            return "Error 9".into();
        };
        for i in 0..3 {
            let mask = 0xe07 << (URF_MOVE[(3 - i) % 3][(axis * 3) as usize] / 3 * 3);
            first_move_filter[i] |= mask;
            last_move_filter[i + 3] |= mask;
        }
        is_axis_restricted = true;
    }
    if let Some(l) = last_axis {
        let Some(axis) = str2axis(l) else {
            return "Error 9".into();
        };
        for i in 0..3 {
            let mask = 0xe07 << (URF_MOVE[(3 - i) % 3][(axis * 3) as usize] / 3 * 3);
            last_move_filter[i] |= mask;
            first_move_filter[i + 3] |= mask;
        }
        is_axis_restricted = true;
    }
    run_search(
        facelets,
        max_depth,
        probe_max,
        probe_min,
        verbose,
        clock,
        true,
        first_move_filter,
        last_move_filter,
        is_axis_restricted,
    )
    .0
}

/// Plain `cs.min2phase.Search.solution(facelets, maxDepth, probeMax, probeMin,
/// verbose)` (not SearchWCA): limited by the number of phase-2 probes, so it is
/// deterministic. Returns the solution (or "Error N") and `length()` (`sol`).
/// Moves are separated by single spaces (Java's base class pads "U " to two
/// characters; callers that parse with threephase's `tomove` see no difference).
pub fn solution(
    facelets: &str,
    max_depth: i32,
    probe_max: i64,
    probe_min: i64,
    verbose: i32,
) -> (String, i32) {
    init();
    run_search(
        facelets,
        max_depth,
        probe_max,
        probe_min,
        verbose,
        &mut VirtualClock::default(),
        false,
        [0; 6],
        [0; 6],
        false,
    )
}

#[allow(clippy::too_many_arguments)]
fn run_search(
    facelets: &str,
    max_depth: i32,
    probe_max: i64,
    probe_min: i64,
    verbose: i32,
    clock: &mut dyn Clock,
    wca: bool,
    first_move_filter: [i32; 6],
    last_move_filter: [i32; 6],
    is_axis_restricted: bool,
) -> (String, i32) {
    let t = tables();
    let s = sym_data();
    let mut search = Search {
        t,
        s,
        clock,
        wca,
        mv: [0; 31],
        move_sol: [0; 31],
        self_sym: 0,
        conj_mask: 0,
        urf_idx: 0,
        length1: 0,
        depth1: 0,
        max_dep2: 0,
        sol: 0,
        solution: None,
        probe: 0,
        last_elapsed_millis: 0,
        stalled_entries: 0,
        probe_max: 0,
        probe_min: 0,
        verbose: 0,
        valid1: 0,
        allow_shorter: false,
        cc: CubieCube::default(),
        urf_cubie_cube: [CubieCube::default(); 6],
        urf_coord_cube: [CoordCube::default(); 6],
        phase1_cubie: [CubieCube::default(); 21],
        pre_moves: [0; MAX_PRE_MOVES as usize],
        pre_move_len: 0,
        max_pre_moves: 0,
        first_move_filter,
        last_move_filter,
        is_axis_restricted,
    };
    let sol = search.solution(facelets, max_depth, probe_max, probe_min, verbose);
    (sol, search.sol)
}

/// Search.verify: 0 if `facelets` is a solvable cube, else -1..-6.
pub fn verify(facelets: &str) -> i32 {
    let mut cc = CubieCube::default();
    verify_into(facelets, &mut cc)
}

fn verify_into(facelets: &str, cc: &mut CubieCube) -> i32 {
    let chars: Vec<char> = facelets.chars().collect();
    if chars.len() < 54 {
        // Java: charAt throws -> caught -> -1
        return -1;
    }
    let center = [
        chars[4], chars[13], chars[22], chars[31], chars[40], chars[49],
    ];
    let mut f = [0u8; 54];
    let mut count: i32 = 0;
    for i in 0..54 {
        let Some(idx) = center.iter().position(|&c| c == chars[i]) else {
            return -1;
        };
        f[i] = idx as u8;
        count += 1 << (f[i] << 2);
    }
    if count != 0x999999 {
        return -1;
    }
    to_cubie_cube(&f, cc);
    cc.verify()
}

struct Search<'c> {
    t: &'static Tables,
    s: &'static SymData,
    clock: &'c mut dyn Clock,
    /// SearchWCA (time-limited) vs plain Search (probe-limited).
    wca: bool,
    mv: [i32; 31],
    move_sol: [i32; 31],
    self_sym: i64,
    conj_mask: i32,
    urf_idx: i32,
    length1: i32,
    depth1: i32,
    max_dep2: i32,
    sol: i32,
    solution: Option<String>,
    probe: i64,
    last_elapsed_millis: u64,
    stalled_entries: u64,
    probe_max: i64,
    probe_min: i64,
    verbose: i32,
    valid1: i32,
    allow_shorter: bool,
    cc: CubieCube,
    urf_cubie_cube: [CubieCube; 6],
    urf_coord_cube: [CoordCube; 6],
    phase1_cubie: [CubieCube; 21],
    pre_moves: [i32; MAX_PRE_MOVES as usize],
    pre_move_len: i32,
    max_pre_moves: i32,
    first_move_filter: [i32; 6],
    last_move_filter: [i32; 6],
    is_axis_restricted: bool,
}

impl Search<'_> {
    fn solution(
        &mut self,
        facelets: &str,
        max_depth: i32,
        probe_max: i64,
        probe_min: i64,
        verbose: i32,
    ) -> String {
        let mut cc = self.cc;
        let check = verify_into(facelets, &mut cc);
        self.cc = cc;
        if check != 0 {
            return format!("Error {}", check.abs());
        }
        self.sol = max_depth + 1;
        self.probe = 0;
        self.probe_max = probe_max;
        self.probe_min = probe_min.min(probe_max);
        self.verbose = verbose;
        self.solution = None;
        self.init_search();
        self.search()
    }

    fn init_search(&mut self) {
        self.conj_mask = 0;
        self.self_sym = self.cc.self_symmetry(self.s);
        self.conj_mask |= if (self.self_sym >> 16 & 0xffff) != 0 {
            0x12
        } else {
            0
        };
        self.conj_mask |= if (self.self_sym >> 32 & 0xffff) != 0 {
            0x24
        } else {
            0
        };
        self.conj_mask |= if (self.self_sym >> 48 & 0xffff) != 0 {
            0x38
        } else {
            0
        };
        self.self_sym &= 0xffffffffffff;
        self.max_pre_moves = if self.conj_mask > 7 { 0 } else { MAX_PRE_MOVES };
        for i in 0..6 {
            self.urf_cubie_cube[i] = self.cc;
            let c = self.urf_cubie_cube[i];
            self.urf_coord_cube[i].set_with_prun(self.t, self.s, &c, 20);
            self.cc.urf_conjugate(self.s);
            if i % 3 == 2 {
                self.cc.inv_cubie_cube();
            }
        }
        // SearchWCA.initSearch
        if self.is_axis_restricted {
            self.self_sym = 1;
            self.conj_mask = 0;
            self.max_pre_moves = MAX_PRE_MOVES;
        }
    }

    fn search(&mut self) -> String {
        self.length1 = 0;
        while self.length1 < self.sol {
            self.max_dep2 = MAX_DEPTH2.min(self.sol - self.length1 - 1);
            self.urf_idx = 0;
            while self.urf_idx < 6 {
                if (self.conj_mask & 1 << self.urf_idx) == 0 {
                    let cc = self.urf_cubie_cube[self.urf_idx as usize];
                    if self.phase1_pre_moves(
                        self.max_pre_moves,
                        -30,
                        cc,
                        (self.self_sym & 0xffff) as i32,
                    ) == 0
                    {
                        return self.solution.clone().unwrap_or_else(|| "Error 8".into());
                    }
                }
                self.urf_idx += 1;
            }
            self.length1 += 1;
        }
        self.solution.clone().unwrap_or_else(|| "Error 7".into())
    }

    fn phase1_pre_moves(&mut self, maxl: i32, lm: i32, cc: CubieCube, ssym: i32) -> i32 {
        // SearchWCA override
        if maxl == self.max_pre_moves - 1
            && (jshr(self.last_move_filter[self.urf_idx as usize], lm) & 1) != 0
        {
            return 1;
        }
        self.pre_move_len = self.max_pre_moves - maxl;
        if self.pre_move_len == 0 || (jshr(0x36FB7, lm) & 1) == 0 {
            self.depth1 = self.length1 - self.pre_move_len;
            self.phase1_cubie[0] = cc;
            self.allow_shorter = self.depth1 == MIN_P1LENGTH_PRE && self.pre_move_len != 0;
            let mut node = CoordCube::default();
            if node.set_with_prun(self.t, self.s, &cc, self.depth1)
                && self.phase1(node, ssym, self.depth1, -1) == 0
            {
                return 0;
            }
        }

        if maxl == 0 || self.pre_move_len + MIN_P1LENGTH_PRE >= self.length1 {
            return 1;
        }

        let mut skip_moves = self.s.get_skip_moves(ssym as i64);
        if maxl == 1 || self.pre_move_len + 1 + MIN_P1LENGTH_PRE >= self.length1 {
            skip_moves |= 0x36FB7;
        }

        let lm = lm / 3 * 3;
        let mut m = 0;
        while m < 18 {
            if m == lm || m == lm - 9 || m == lm + 9 {
                m += 3;
                continue;
            }
            if (skip_moves & 1 << m) != 0 {
                m += 1;
                continue;
            }
            let mut pre = CubieCube::default();
            corn_mult(&self.s.move_cube[m as usize], &cc, &mut pre);
            edge_mult(&self.s.move_cube[m as usize], &cc, &mut pre);
            self.pre_moves[(self.max_pre_moves - maxl) as usize] = m;
            let ret = self.phase1_pre_moves(
                maxl - 1,
                m,
                pre,
                ssym & self.s.move_cube_sym[m as usize] as i32,
            );
            if ret == 0 {
                return 0;
            }
            m += 1;
        }
        1
    }

    fn phase1(&mut self, node: CoordCube, ssym: i32, maxl: i32, lm: i32) -> i32 {
        // SearchWCA override
        if maxl == self.depth1 - 1
            && (jshr(self.first_move_filter[self.urf_idx as usize], lm) & 1) != 0
        {
            return 1;
        }
        if node.prun == 0 && maxl < 5 {
            if self.allow_shorter || maxl == 0 {
                self.depth1 -= maxl;
                let ret = self.init_phase2_pre();
                self.depth1 += maxl;
                return ret;
            } else {
                return 1;
            }
        }

        let skip_moves = self.s.get_skip_moves(ssym as i64);

        let mut axis = 0;
        while axis < 18 {
            if axis == lm || axis == lm - 9 {
                axis += 3;
                continue;
            }
            for power in 0..3 {
                let m = axis + power;
                if skip_moves != 0 && (skip_moves & 1 << m) != 0 {
                    continue;
                }
                let mut next = CoordCube::default();
                let prun = next.do_move_prun(self.t, self.s, &node, m);
                if prun > maxl {
                    break;
                } else if prun == maxl {
                    continue;
                }
                let prun = next.do_move_prun_conj(self.t, self.s, &node, m);
                if prun > maxl {
                    break;
                } else if prun == maxl {
                    continue;
                }
                self.mv[(self.depth1 - maxl) as usize] = m;
                self.valid1 = self.valid1.min(self.depth1 - maxl);
                let ret = self.phase1(
                    next,
                    ssym & self.s.move_cube_sym[m as usize] as i32,
                    maxl - 1,
                    axis,
                );
                if ret == 0 {
                    return 0;
                } else if ret >= 2 {
                    break;
                }
            }
            axis += 3;
        }
        1
    }

    fn get_perm_sym_inv(&self, idx: i32, sym: i32, is_corner: bool) -> i32 {
        let mut idxi = self.t.perm_inv_edge_sym[idx as usize] as i32;
        if is_corner {
            idxi = esym2csym(idxi);
        }
        idxi & 0xfff0 | self.s.sym_mult[(idxi & 0xf) as usize][sym as usize]
    }

    fn init_phase2_pre(&mut self) -> i32 {
        if self.wca {
            // A working millisecond clock advances every ~200 entries on the
            // reference machine; even a 100 ms-resolution clock (Firefox
            // resistFingerprinting) advances every ~20,000. Allow 200,000
            // consecutive entries without progress before treating the clock
            // as frozen/backwards. VirtualClock advances every entry, so this
            // does not limit deterministic runs or total search probes.
            const STALL_LIMIT: u64 = 200_000;
            self.clock.tick();
            let elapsed = self.clock.elapsed_millis();
            if elapsed > self.last_elapsed_millis {
                self.last_elapsed_millis = elapsed;
                self.stalled_entries = 0;
            } else {
                self.stalled_entries += 1;
                if self.stalled_entries >= STALL_LIMIT {
                    return 0;
                }
            }
            // SearchWCA override: time limit instead of probe count.
            let limit = if self.solution.is_none() {
                self.probe_max
            } else {
                self.probe_min
            };
            if elapsed as i64 >= limit {
                return 0;
            }
            self.probe = -1;
        }
        // Search.initPhase2Pre
        let limit = if self.solution.is_none() {
            self.probe_max
        } else {
            self.probe_min
        };
        if self.probe >= limit {
            return 0;
        }
        self.probe += 1;

        let (t, s) = (self.t, self.s);
        for i in self.valid1.max(0)..self.depth1 {
            let i = i as usize;
            let mut next = CubieCube::default();
            corn_mult(
                &self.phase1_cubie[i],
                &s.move_cube[self.mv[i] as usize],
                &mut next,
            );
            edge_mult(
                &self.phase1_cubie[i],
                &s.move_cube[self.mv[i] as usize],
                &mut next,
            );
            self.phase1_cubie[i + 1] = next;
        }
        self.valid1 = self.depth1;

        let d1 = self.depth1 as usize;
        let mut p2corn = self.phase1_cubie[d1].get_cperm_sym(t);
        let mut p2csym = p2corn & 0xf;
        p2corn >>= 4;
        let mut p2edge = self.phase1_cubie[d1].get_eperm_sym(t);
        let mut p2esym = p2edge & 0xf;
        p2edge >>= 4;
        let mut p2mid = self.phase1_cubie[d1].get_mperm();
        let mut edgei = self.get_perm_sym_inv(p2edge, p2esym, false);
        let mut corni = self.get_perm_sym_inv(p2corn, p2csym, true);

        let last_move = if self.depth1 == 0 {
            -1
        } else {
            self.mv[d1 - 1]
        };
        let last_pre = if self.pre_move_len == 0 {
            -1
        } else {
            self.pre_moves[(self.pre_move_len - 1) as usize]
        };

        let mut ret = 0;
        let p2switch_max =
            (if self.pre_move_len == 0 { 1 } else { 2 }) * (if self.depth1 == 0 { 1 } else { 2 });
        let mut p2switch_mask = (1 << p2switch_max) - 1;
        for p2switch in 0..p2switch_max {
            // 0 normal; 1 lastmove; 2 lastmove + premove; 3 premove
            if (p2switch_mask >> p2switch & 1) != 0 {
                p2switch_mask &= !(1 << p2switch);
                ret = self.init_phase2(p2corn, p2csym, p2edge, p2esym, p2mid, edgei, corni);
                if ret == 0 || ret > 2 {
                    break;
                } else if ret == 2 {
                    p2switch_mask &= 0x4 << p2switch;
                }
            }
            if p2switch_mask == 0 {
                break;
            }
            if (p2switch & 1) == 0 && self.depth1 > 0 {
                let m = STD2UD[(last_move / 3 * 3 + 1) as usize];
                self.mv[d1 - 1] = UD2STD[m as usize] * 2 - self.mv[d1 - 1];

                let m = m as usize;
                p2mid = t.mperm_move[p2mid as usize * PERM_MOVE_W + m] as i32;
                p2corn = t.cperm_move
                    [p2corn as usize * PERM_MOVE_W + s.sym_move_ud[p2csym as usize][m] as usize]
                    as i32;
                p2csym = s.sym_mult[(p2corn & 0xf) as usize][p2csym as usize];
                p2corn >>= 4;
                p2edge = t.eperm_move
                    [p2edge as usize * PERM_MOVE_W + s.sym_move_ud[p2esym as usize][m] as usize]
                    as i32;
                p2esym = s.sym_mult[(p2edge & 0xf) as usize][p2esym as usize];
                p2edge >>= 4;
                corni = self.get_perm_sym_inv(p2corn, p2csym, true);
                edgei = self.get_perm_sym_inv(p2edge, p2esym, false);
            } else if self.pre_move_len > 0 {
                let m = STD2UD[(last_pre / 3 * 3 + 1) as usize];
                let pi = (self.pre_move_len - 1) as usize;
                self.pre_moves[pi] = UD2STD[m as usize] * 2 - self.pre_moves[pi];

                let m = m as usize;
                p2mid = t.mperm_inv
                    [t.mperm_move[t.mperm_inv[p2mid as usize] as usize * PERM_MOVE_W + m] as usize]
                    as i32;
                p2corn = t.cperm_move[(corni >> 4) as usize * PERM_MOVE_W
                    + s.sym_move_ud[(corni & 0xf) as usize][m] as usize]
                    as i32;
                corni = p2corn & !0xf | s.sym_mult[(p2corn & 0xf) as usize][(corni & 0xf) as usize];
                p2corn = self.get_perm_sym_inv(corni >> 4, corni & 0xf, true);
                p2csym = p2corn & 0xf;
                p2corn >>= 4;
                p2edge = t.eperm_move[(edgei >> 4) as usize * PERM_MOVE_W
                    + s.sym_move_ud[(edgei & 0xf) as usize][m] as usize]
                    as i32;
                edgei = p2edge & !0xf | s.sym_mult[(p2edge & 0xf) as usize][(edgei & 0xf) as usize];
                p2edge = self.get_perm_sym_inv(edgei >> 4, edgei & 0xf, false);
                p2esym = p2edge & 0xf;
                p2edge >>= 4;
            }
        }
        if self.depth1 > 0 {
            self.mv[d1 - 1] = last_move;
        }
        if self.pre_move_len > 0 {
            self.pre_moves[(self.pre_move_len - 1) as usize] = last_pre;
        }
        if ret == 0 {
            0
        } else {
            2
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn init_phase2(
        &mut self,
        p2corn: i32,
        p2csym: i32,
        p2edge: i32,
        p2esym: i32,
        p2mid: i32,
        edgei: i32,
        corni: i32,
    ) -> i32 {
        let (t, s) = (self.t, self.s);
        let prun = get_pruning(
            &t.eperm_comb_prun,
            (edgei >> 4) as usize * N_COMB
                + t.comb_conj[t.perm2combp[(corni >> 4) as usize] as usize * COMB_CONJ_W
                    + s.sym_mult_inv[(edgei & 0xf) as usize][(corni & 0xf) as usize] as usize]
                    as usize,
        )
        .max(
            get_pruning(
                &t.eperm_comb_prun,
                p2edge as usize * N_COMB
                    + t.comb_conj[t.perm2combp[p2corn as usize] as usize * COMB_CONJ_W
                        + s.sym_mult_inv[p2esym as usize][p2csym as usize] as usize]
                        as usize,
            )
            .max(get_pruning(
                &t.mcperm_prun,
                p2corn as usize * N_MPERM
                    + t.mperm_conj[p2mid as usize * MPERM_CONJ_W + p2csym as usize] as usize,
            )),
        );

        if prun > self.max_dep2 {
            return prun - self.max_dep2;
        }

        let mut depth2 = self.max_dep2;
        while depth2 >= prun {
            let ret = self.phase2(
                p2edge,
                p2esym,
                p2corn,
                p2csym,
                p2mid,
                depth2,
                self.depth1,
                10,
            );
            if ret < 0 {
                break;
            }
            depth2 -= ret;
            self.sol = 0;
            for i in 0..(self.depth1 + depth2) as usize {
                self.append_sol_move(self.mv[i]);
            }
            for i in (0..self.pre_move_len as usize).rev() {
                self.append_sol_move(self.pre_moves[i]);
            }
            self.solution = Some(self.solution_to_string());
            depth2 -= 1;
        }

        if depth2 != self.max_dep2 {
            self.max_dep2 = MAX_DEPTH2.min(self.sol - self.length1 - 1);
            return if self.probe >= self.probe_min { 0 } else { 1 };
        }
        1
    }

    fn append_sol_move(&mut self, cur_move: i32) {
        if self.sol == 0 {
            self.move_sol[0] = cur_move;
            self.sol = 1;
            return;
        }
        let sol = self.sol as usize;
        let axis_cur = cur_move / 3;
        let axis_last = self.move_sol[sol - 1] / 3;
        if axis_cur == axis_last {
            let pow = (cur_move % 3 + self.move_sol[sol - 1] % 3 + 1) % 4;
            if pow == 3 {
                self.sol -= 1;
            } else {
                self.move_sol[sol - 1] = axis_cur * 3 + pow;
            }
            return;
        }
        if sol > 1 && axis_cur % 3 == axis_last % 3 && axis_cur == self.move_sol[sol - 2] / 3 {
            let pow = (cur_move % 3 + self.move_sol[sol - 2] % 3 + 1) % 4;
            if pow == 3 {
                self.move_sol[sol - 2] = self.move_sol[sol - 1];
                self.sol -= 1;
            } else {
                self.move_sol[sol - 2] = axis_cur * 3 + pow;
            }
            return;
        }
        self.move_sol[sol] = cur_move;
        self.sol += 1;
    }

    /// SearchWCA.phase2.
    #[allow(clippy::too_many_arguments)]
    fn phase2(
        &mut self,
        edge: i32,
        esym: i32,
        corn: i32,
        csym: i32,
        mid: i32,
        maxl: i32,
        depth: i32,
        lm: i32,
    ) -> i32 {
        let (t, s) = (self.t, self.s);
        let urf = self.urf_idx as usize;
        if self.depth1 == 0
            && depth == 1
            && (jshr(self.first_move_filter[urf], UD2STD[lm as usize]) & 1) != 0
        {
            return -1;
        }
        if edge == 0
            && corn == 0
            && mid == 0
            && (self.pre_move_len > 0
                || (jshr(self.last_move_filter[urf], UD2STD[lm as usize]) & 1) == 0)
        {
            return maxl;
        }
        let move_mask = CKMV2BIT[lm as usize];
        let mut m: i32 = 0;
        while m < 10 {
            'mv: {
                if (move_mask >> m & 1) != 0 {
                    m += 0x42 >> m & 3;
                    break 'mv;
                }
                let mu = m as usize;
                let midx = t.mperm_move[mid as usize * PERM_MOVE_W + mu] as i32;
                let mut cornx = t.cperm_move
                    [corn as usize * PERM_MOVE_W + s.sym_move_ud[csym as usize][mu] as usize]
                    as i32;
                let csymx = s.sym_mult[(cornx & 0xf) as usize][csym as usize];
                cornx >>= 4;
                let mut edgex = t.eperm_move
                    [edge as usize * PERM_MOVE_W + s.sym_move_ud[esym as usize][mu] as usize]
                    as i32;
                let esymx = s.sym_mult[(edgex & 0xf) as usize][esym as usize];
                edgex >>= 4;
                let edgei = self.get_perm_sym_inv(edgex, esymx, false);
                let corni = self.get_perm_sym_inv(cornx, csymx, true);

                let prun = get_pruning(
                    &t.eperm_comb_prun,
                    (edgei >> 4) as usize * N_COMB
                        + t.comb_conj[t.perm2combp[(corni >> 4) as usize] as usize * COMB_CONJ_W
                            + s.sym_mult_inv[(edgei & 0xf) as usize][(corni & 0xf) as usize]
                                as usize] as usize,
                );
                if prun > maxl + 1 {
                    return maxl - prun + 1;
                } else if prun >= maxl {
                    m += 0x42 >> m & 3 & (maxl - prun);
                    break 'mv;
                }
                let prun = get_pruning(
                    &t.mcperm_prun,
                    cornx as usize * N_MPERM
                        + t.mperm_conj[midx as usize * MPERM_CONJ_W + csymx as usize] as usize,
                )
                .max(get_pruning(
                    &t.eperm_comb_prun,
                    edgex as usize * N_COMB
                        + t.comb_conj[t.perm2combp[cornx as usize] as usize * COMB_CONJ_W
                            + s.sym_mult_inv[esymx as usize][csymx as usize] as usize]
                            as usize,
                ));
                if prun >= maxl {
                    m += 0x42 >> m & 3 & (maxl - prun);
                    break 'mv;
                }
                let ret = self.phase2(edgex, esymx, cornx, csymx, midx, maxl - 1, depth + 1, m);
                if ret >= 0 {
                    self.mv[depth as usize] = UD2STD[mu];
                    return ret;
                }
            }
            m += 1;
        }
        -1
    }

    /// SearchWCA.solutionToString.
    fn solution_to_string(&self) -> String {
        let mut sb = String::new();
        let urf = if (self.verbose & INVERSE_SOLUTION) != 0 {
            (self.urf_idx + 3) % 6
        } else {
            self.urf_idx
        } as usize;
        let sep = (self.verbose & USE_SEPARATOR) != 0;
        if urf < 3 {
            for s in 0..self.sol {
                if sep && s == self.depth1 {
                    sb.push('.');
                }
                sb.push_str(MOVE2STR[URF_MOVE[urf][self.move_sol[s as usize] as usize] as usize]);
                sb.push(' ');
            }
        } else {
            for s in (0..self.sol).rev() {
                sb.push_str(MOVE2STR[URF_MOVE[urf][self.move_sol[s as usize] as usize] as usize]);
                sb.push(' ');
                if sep && s == self.depth1 {
                    sb.push('.');
                }
            }
        }
        if (self.verbose & APPEND_LENGTH) != 0 {
            sb.push_str(&format!("({}f)", self.sol));
        }
        sb
    }
}
