//! Port of cs/sq12phase/Search.java.
use super::{
    full_cube::FullCube,
    shape::{METRIC, WCA_TURN_METRIC},
    square::Square,
    tables,
};

/// Output the inverse of the solution (i.e. a generator).
pub const INVERSE_SOLUTION: i32 = 0x2;

const PRUN_INC: i32 = if METRIC == WCA_TURN_METRIC { 2 } else { 1 };

/// sq12phase solver. Holds only per-call scratch state.
#[derive(Clone, Debug)]
pub struct Search {
    mv: [i32; 100],
    c: FullCube,
    d: FullCube,
    sq: Square,
    length1: i32,
    movelen1: i32,
    maxlen2: i32,
    verbose: i32,
    sol_string: Option<String>,
}

impl Default for Search {
    fn default() -> Self {
        Self::new()
    }
}

fn count0xf(mut val: i32) -> i32 {
    val &= val >> 1;
    val &= val >> 2;
    (val & 0x11111111).count_ones() as i32
}

impl Search {
    pub fn new() -> Self {
        tables();
        Self {
            mv: [0; 100],
            c: FullCube::new(),
            d: FullCube::new(),
            sq: Square::default(),
            length1: 0,
            movelen1: 0,
            maxlen2: 0,
            verbose: 0,
            sol_string: None,
        }
    }

    /// Two-phase (suboptimal) solution; `None` mirrors Java's null.
    pub fn solution(&mut self, c: &FullCube, verbose: i32) -> Option<String> {
        let shape_prun = &tables().shape.shape_prun;
        self.c = c.clone();
        self.verbose = verbose;
        self.sol_string = None;
        let shape = self.c.get_shape_idx(&tables().shape.shape_idx);
        self.length1 = shape_prun[shape as usize];
        while self.length1 < 100 {
            self.maxlen2 = (31 - self.length1).min(17);
            if self.ida_phase1(shape, shape_prun[shape as usize], self.length1, 0, -1) {
                break;
            }
            self.length1 += 1;
        }
        self.sol_string.take()
    }

    /// Optimal solution of at most `maxl` WCA moves; `None` mirrors Java's null.
    pub fn solution_opt(&mut self, c: &FullCube, maxl: i32, verbose: i32) -> Option<String> {
        let shape_prun_opt = &tables().shape.shape_prun_opt;
        self.c = c.clone();
        self.verbose = verbose;
        self.sol_string = None;
        let shape = self.c.get_shape_idx(&tables().shape.shape_idx);
        self.length1 = shape_prun_opt[shape as usize] * PRUN_INC;
        while self.length1 <= maxl * PRUN_INC {
            if self.phase1_opt(
                shape,
                shape_prun_opt[shape as usize],
                self.length1,
                0,
                -1,
                0,
            ) {
                break;
            }
            self.length1 += PRUN_INC;
        }
        self.sol_string.take()
    }

    fn phase1_opt(
        &mut self,
        shape: i32,
        _prunvalue: i32,
        maxl: i32,
        depth: i32,
        lm: i32,
        last_turns: i32,
    ) -> bool {
        let t = &tables().shape;
        let i = count0xf((last_turns ^ !0x000000) & 0xff00ff)
            - count0xf((last_turns ^ !0x666666) & 0xff00ff);
        if i < 0 || i == 0 && (last_turns >> 20 & 0xf) >= 6 {
            return false;
        }

        if maxl / PRUN_INC == 0 {
            self.movelen1 = depth;
            if self.is_solved_in_phase1() {
                return true;
            }
            if maxl == 0 {
                return false;
            }
        }
        //try each possible move. First twist;
        if lm != 0 {
            let shapex = t.twist_move[shape as usize];
            let prun = t.shape_prun_opt[shapex as usize];
            if prun < maxl / PRUN_INC {
                self.mv[depth as usize] = 0;
                let next_maxl = (maxl / PRUN_INC - 1) * PRUN_INC;
                if self.phase1_opt(shapex, prun, next_maxl, depth + 1, 0, last_turns << 8) {
                    return true;
                }
            }
        }

        //Try top layer
        let mut shapex = shape;
        if lm <= 0 {
            let mut m = 0;
            loop {
                m += t.top_move[shapex as usize];
                shapex = m >> 4;
                m &= 0xf;
                if m >= 12 {
                    break;
                }
                let prun = t.shape_prun_opt[shapex as usize];
                if prun * PRUN_INC > maxl + PRUN_INC - 1 {
                    break;
                } else if prun * PRUN_INC < maxl + PRUN_INC - 1 {
                    self.mv[depth as usize] = m;
                    if self.phase1_opt(shapex, prun, maxl - 1, depth + 1, 1, last_turns | m << 4) {
                        return true;
                    }
                }
            }
        }

        shapex = shape;
        //Try bottom layer
        if lm <= 1 {
            let mut m = 0;
            loop {
                m += t.bottom_move[shapex as usize];
                shapex = m >> 4;
                m &= 0xf;
                if m >= 12 {
                    break;
                }
                let prun = t.shape_prun_opt[shapex as usize];
                if prun * PRUN_INC > maxl + PRUN_INC - 1 {
                    break;
                } else if prun * PRUN_INC < maxl + PRUN_INC - 1 {
                    self.mv[depth as usize] = -m;
                    if self.phase1_opt(shapex, prun, maxl - 1, depth + 1, 2, last_turns | m) {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn ida_phase1(&mut self, shape: i32, prunvalue: i32, maxl: i32, depth: i32, lm: i32) -> bool {
        let t = &tables().shape;
        if prunvalue == 0 && maxl < 4 {
            self.movelen1 = depth;
            return maxl == 0 && self.init_phase2();
        }

        //try each possible move. First twist;
        if lm != 0 {
            let shapex = t.twist_move[shape as usize];
            let prun = t.shape_prun[shapex as usize];
            if prun < maxl {
                self.mv[depth as usize] = 0;
                if self.ida_phase1(shapex, prun, maxl - 1, depth + 1, 0) {
                    return true;
                }
            }
        }
        //Try top layer
        if lm <= 0 {
            let mut m = 0;
            let mut shapex = shape;
            loop {
                m += t.top_move[shapex as usize];
                shapex = m >> 4;
                m &= 0xf;
                if m >= 12 {
                    break;
                }
                let prun = t.shape_prun[shapex as usize];
                if prun > maxl {
                    break;
                } else if prun < maxl {
                    self.mv[depth as usize] = m;
                    if self.ida_phase1(shapex, prun, maxl - 1, depth + 1, 1) {
                        return true;
                    }
                }
            }
        }

        //Try bottom layer
        if lm <= 1 {
            let mut m = 0;
            let mut shapex = shape;
            loop {
                m += t.bottom_move[shapex as usize];
                shapex = m >> 4;
                m &= 0xf;
                if m >= 6 {
                    break;
                }
                let prun = t.shape_prun[shapex as usize];
                if prun > maxl {
                    break;
                } else if prun < maxl {
                    self.mv[depth as usize] = -m;
                    if self.ida_phase1(shapex, prun, maxl - 1, depth + 1, 2) {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn is_solved_in_phase1(&mut self) -> bool {
        self.d.copy_from(&self.c);
        for i in 0..self.movelen1 as usize {
            self.d.do_move(self.mv[i]);
        }
        let is_solved = self.d.is_solved();
        if is_solved {
            self.sol_string = Some(self.move2string(self.movelen1));
        }
        is_solved
    }

    fn init_phase2(&mut self) -> bool {
        let sq_t = &tables().square;
        self.d.copy_from(&self.c);
        for i in 0..self.movelen1 as usize {
            self.d.do_move(self.mv[i]);
        }
        // Java: assert Shape.ShapePrun[d.getShapeIdx()] == 0 (asserts disabled).
        let mut sq = self.sq;
        self.d.get_square(&mut sq);
        self.sq = sq;

        let edge = sq.edgeperm;
        let corner = sq.cornperm;
        let ml = sq.ml;

        let prun = (sq_t.square_prun[(sq.edgeperm << 1 | ml) as usize] as i32)
            .max(sq_t.square_prun[(sq.cornperm << 1 | ml) as usize] as i32);

        for i in prun..self.maxlen2 {
            if self.ida_phase2(
                edge,
                corner,
                sq.top_edge_first,
                sq.bot_edge_first,
                ml,
                i,
                self.movelen1,
                0,
            ) {
                self.sol_string = Some(self.move2string(i + self.movelen1));
                return true;
            }
        }
        false
    }

    fn move2string(&self, len: i32) -> String {
        let len = len as usize;
        let mut s = String::new();
        let mut output_moves = vec![0i32; len];
        if (self.verbose & INVERSE_SOLUTION) != 0 {
            for i in (0..len).rev() {
                let m = self.mv[i];
                output_moves[len - 1 - i] = if m > 0 {
                    12 - m
                } else if m < 0 {
                    -12 - m
                } else {
                    m
                };
            }
        } else {
            output_moves.copy_from_slice(&self.mv[..len]);
        }

        let (mut top, mut bottom) = (0, 0);
        for &val in &output_moves {
            if val > 0 {
                top = if val > 6 { val - 12 } else { val };
            } else if val < 0 {
                bottom = if -val > 6 { -val - 12 } else { -val };
            } else {
                if top == 0 && bottom == 0 {
                    s.push_str(" / ");
                } else {
                    s.push_str(&format!("({top},{bottom}) / "));
                }
                top = 0;
                bottom = 0;
            }
        }
        if top != 0 || bottom != 0 {
            s.push_str(&format!("({top},{bottom})"));
        }
        s
    }

    #[allow(clippy::too_many_arguments)]
    fn ida_phase2(
        &mut self,
        edge: i32,
        corner: i32,
        top_edge_first: bool,
        bot_edge_first: bool,
        ml: i32,
        maxl: i32,
        depth: i32,
        lm: i32,
    ) -> bool {
        let t = &tables().square;
        let prun_at = |perm: i32, ml: i32| t.square_prun[(perm << 1 | ml) as usize] as i32;
        if maxl == 0 && !top_edge_first && bot_edge_first {
            // Java: assert edge == 0 && corner == 0 && ml == 0 (asserts disabled).
            return true;
        }

        //try each possible move. First twist;
        if lm != 0 && top_edge_first == bot_edge_first {
            let edgex = t.twist_move[edge as usize] as i32;
            let cornerx = t.twist_move[corner as usize] as i32;

            if prun_at(edgex, 1 - ml) < maxl && prun_at(cornerx, 1 - ml) < maxl {
                self.mv[depth as usize] = 0;
                if self.ida_phase2(
                    edgex,
                    cornerx,
                    top_edge_first,
                    bot_edge_first,
                    1 - ml,
                    maxl - 1,
                    depth + 1,
                    0,
                ) {
                    return true;
                }
            }
        }

        //Try top layer
        if lm <= 0 {
            let mut top_edge_firstx = !top_edge_first;
            let mut edgex = if top_edge_firstx {
                t.top_move[edge as usize] as i32
            } else {
                edge
            };
            let mut cornerx = if top_edge_firstx {
                corner
            } else {
                t.top_move[corner as usize] as i32
            };
            let mut m = if top_edge_firstx { 1 } else { 2 };
            let mut prun1 = prun_at(edgex, ml);
            let mut prun2 = prun_at(cornerx, ml);
            // Java tests `prun1 <= maxl` twice (prun2 is never checked here).
            while m < 12 && prun1 <= maxl {
                if prun1 < maxl && prun2 < maxl {
                    self.mv[depth as usize] = m;
                    if self.ida_phase2(
                        edgex,
                        cornerx,
                        top_edge_firstx,
                        bot_edge_first,
                        ml,
                        maxl - 1,
                        depth + 1,
                        1,
                    ) {
                        return true;
                    }
                }
                top_edge_firstx = !top_edge_firstx;
                if top_edge_firstx {
                    edgex = t.top_move[edgex as usize] as i32;
                    prun1 = prun_at(edgex, ml);
                    m += 1;
                } else {
                    cornerx = t.top_move[cornerx as usize] as i32;
                    prun2 = prun_at(cornerx, ml);
                    m += 2;
                }
            }
        }

        if lm <= 1 {
            let mut bot_edge_firstx = !bot_edge_first;
            let mut edgex = if bot_edge_firstx {
                t.bottom_move[edge as usize] as i32
            } else {
                edge
            };
            let mut cornerx = if bot_edge_firstx {
                corner
            } else {
                t.bottom_move[corner as usize] as i32
            };
            let mut m = if bot_edge_firstx { 1 } else { 2 };
            let mut prun1 = prun_at(edgex, ml);
            let mut prun2 = prun_at(cornerx, ml);
            // Java tests `prun1 <= maxl` twice (prun2 is never checked here).
            while m < (if maxl > 6 { 6 } else { 12 }) && prun1 <= maxl {
                if prun1 < maxl && prun2 < maxl {
                    self.mv[depth as usize] = -m;
                    if self.ida_phase2(
                        edgex,
                        cornerx,
                        top_edge_first,
                        bot_edge_firstx,
                        ml,
                        maxl - 1,
                        depth + 1,
                        2,
                    ) {
                        return true;
                    }
                }
                bot_edge_firstx = !bot_edge_firstx;
                if bot_edge_firstx {
                    edgex = t.bottom_move[edgex as usize] as i32;
                    prun1 = prun_at(edgex, ml);
                    m += 1;
                } else {
                    cornerx = t.bottom_move[cornerx as usize] as i32;
                    prun2 = prun_at(cornerx, ml);
                    m += 2;
                }
            }
        }
        false
    }
}
