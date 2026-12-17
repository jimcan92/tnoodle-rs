//! Port of cs/threephase/Search.java (the randomState path).
use super::center1::Center1;
use super::center2::Center2;
use super::center3::Center3;
use super::cubes::FullCube;
use super::edge3::{Edge3, N_RAW};
use super::util::{tomove, BW3, DW3, FW1, MOVE2STD, MOVE3STD, UW1};
use super::{tables, Tables};
use crate::rng::JavaRandom;

const PHASE1_SOLUTIONS: i32 = 10000;
const PHASE2_ATTEMPTS: usize = 500;
const PHASE2_SOLUTIONS: usize = 100;
const PHASE3_ATTEMPTS: usize = 100;

/// java.util.PriorityQueue<FullCube> with FullCube.ValueComparator
/// (`c2.value - c1.value`, i.e. a max-heap on value), reproducing the exact
/// heap array layout so that `toArray()` order matches Java.
#[derive(Default)]
struct JavaPriorityQueue {
    es: Vec<FullCube>,
}

impl JavaPriorityQueue {
    #[inline]
    fn cmp(a: &FullCube, b: &FullCube) -> i32 {
        b.value - a.value
    }

    fn offer(&mut self, x: FullCube) {
        let mut k = self.es.len();
        self.es.push(x);
        while k > 0 {
            let parent = (k - 1) >> 1;
            if Self::cmp(&x, &self.es[parent]) >= 0 {
                break;
            }
            self.es[k] = self.es[parent];
            k = parent;
        }
        self.es[k] = x;
    }

    fn poll(&mut self) -> FullCube {
        let result = self.es[0];
        let x = self.es.pop().expect("poll on empty queue");
        let n = self.es.len();
        if n > 0 {
            let mut k = 0;
            let half = n >> 1;
            while k < half {
                let mut child = (k << 1) + 1;
                let right = child + 1;
                if right < n && Self::cmp(&self.es[child], &self.es[right]) > 0 {
                    child = right;
                }
                if Self::cmp(&x, &self.es[child]) <= 0 {
                    break;
                }
                self.es[k] = self.es[child];
                k = child;
            }
            self.es[k] = x;
        }
        result
    }
}

/// cs.threephase.Search. One instance keeps state between calls exactly like
/// Java (TNoodle keeps one per puzzle per thread); in particular `e12` and
/// `add1` carry over, which can influence later results.
pub struct Search {
    t: &'static Tables,
    p1sols: JavaPriorityQueue,
    move1: [i32; 15],
    move2: [i32; 20],
    move3: [i32; 20],
    length1: i32,
    length2: i32,
    add1: bool,
    c: FullCube,
    c1: FullCube,
    c2: FullCube,
    ct2: Center2,
    ct3: Center3,
    e12: Edge3,
    tempe: [Edge3; 20],
    p1_sols_cnt: i32,
    arr2: Vec<FullCube>,
    arr2idx: usize,
    pub inverse_solution: bool,
    pub with_rotation: bool,
}

impl std::fmt::Debug for Search {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("threephase::Search")
    }
}

impl Default for Search {
    fn default() -> Self {
        Self::new()
    }
}

impl Search {
    /// `new Search()`; builds the (shared, lazily initialised) tables.
    pub fn new() -> Self {
        Self {
            t: tables(),
            p1sols: JavaPriorityQueue::default(),
            move1: [0; 15],
            move2: [0; 20],
            move3: [0; 20],
            length1: 0,
            length2: 0,
            add1: false,
            c: FullCube::default(),
            c1: FullCube::default(),
            c2: FullCube::default(),
            ct2: Center2::default(),
            ct3: Center3::default(),
            e12: Edge3::default(),
            tempe: [Edge3::default(); 20],
            p1_sols_cnt: 0,
            arr2: vec![FullCube::default(); PHASE2_SOLUTIONS],
            arr2idx: 0,
            inverse_solution: true,
            with_rotation: false,
        }
    }

    /// randomState(Random): a scramble (generator) for a uniformly random
    /// 4x4x4 state.
    pub fn random_state(&mut self, r: &mut dyn JavaRandom) -> String {
        self.c = FullCube::random(r);
        self.do_search()
    }

    fn do_search(&mut self) -> String {
        let t = self.t;
        let c1t = &t.center1;
        let center = self.c.get_center().ct;
        let ud = Center1::from_center(&center, 0).getsym(&c1t.sym2raw);
        let fb = Center1::from_center(&center, 1).getsym(&c1t.sym2raw);
        let rl = Center1::from_center(&center, 2).getsym(&c1t.sym2raw);
        let udprun = c1t.csprun[(ud >> 6) as usize] as i32;
        let fbprun = c1t.csprun[(fb >> 6) as usize] as i32;
        let rlprun = c1t.csprun[(rl >> 6) as usize] as i32;

        self.p1_sols_cnt = 0;
        self.arr2idx = 0;
        self.p1sols.es.clear();

        self.length1 = udprun.min(fbprun).min(rlprun);
        while self.length1 < 100 {
            let l = self.length1;
            if rlprun <= l && self.search1(rl >> 6, rl & 0x3f, l, -1, 0)
                || udprun <= l && self.search1(ud >> 6, ud & 0x3f, l, -1, 0)
                || fbprun <= l && self.search1(fb >> 6, fb & 0x3f, l, -1, 0)
            {
                break;
            }
            self.length1 += 1;
        }

        let mut p1_sols_arr: Vec<FullCube> = self.p1sols.es.clone();
        // Arrays.sort(Object[]) is a stable merge sort on compareTo.
        p1_sols_arr.sort_by_key(|c| c.value);

        let mut max_length2 = 9;
        let mut length12;
        loop {
            length12 = p1_sols_arr[0].value;
            'out: while length12 < 100 {
                for i in 0..p1_sols_arr.len() {
                    if p1_sols_arr[i].value > length12 {
                        break;
                    }
                    if length12 - p1_sols_arr[i].length1 > max_length2 {
                        continue;
                    }
                    self.c1 = p1_sols_arr[i];
                    let center = self.c1.get_center().ct;
                    let par = self.c1.get_edge().get_parity();
                    self.ct2.set(&center, par);
                    let s2ct = self.ct2.getct();
                    let s2rl = self.ct2.getrl();
                    self.length1 = p1_sols_arr[i].length1;
                    self.length2 = length12 - p1_sols_arr[i].length1;
                    if self.search2(s2ct, s2rl, self.length2, 28, 0) {
                        break 'out;
                    }
                }
                length12 += 1;
            }
            max_length2 += 1;
            if length12 != 100 {
                break;
            }
        }

        self.arr2[..self.arr2idx].sort_by_key(|c| c.value);
        let mut index = 0;
        let mut max_length3 = 13;
        let mut length123;
        loop {
            length123 = self.arr2[0].value;
            'out2: while length123 < 100 {
                for i in 0..self.arr2idx.min(PHASE3_ATTEMPTS) {
                    if self.arr2[i].value > length123 {
                        break;
                    }
                    let rest = length123 - self.arr2[i].length1 - self.arr2[i].length2;
                    if rest > max_length3 {
                        continue;
                    }
                    let edge_cube = *self.arr2[i].get_edge();
                    let eparity = self.e12.set_cube(&edge_cube);
                    let center = self.arr2[i].get_center().ct;
                    let cpar = self.arr2[i].get_corner().get_parity();
                    self.ct3.set(&center, eparity ^ cpar);
                    let ct = self.ct3.getct();
                    let edge = self.e12.get(10);
                    let prun = t.edge3.getprun(self.e12.getsym(&t.edge3));
                    let lm = 20;
                    if prun <= rest && self.search3(edge, ct, prun, rest, lm, 0) {
                        index = i;
                        break 'out2;
                    }
                }
                length123 += 1;
            }
            max_length3 += 1;
            if length123 != 100 {
                break;
            }
        }

        let mut solcube = self.arr2[index];
        self.length1 = solcube.length1;
        self.length2 = solcube.length2;
        let length = length123 - self.length1 - self.length2;
        for i in 0..length as usize {
            solcube.do_move(MOVE3STD[self.move3[i] as usize]);
        }

        let facelet = solcube.to333_facelet();
        let (sol, _len333) = crate::min2phase::solution(&facelet, 21, 1000000, 500, 0);
        assert!(
            !sol.starts_with("Error"),
            "threephase: min2phase {sol} for {facelet}"
        );
        for m in tomove(&sol) {
            solcube.do_move(m);
        }
        solcube.get_move_string(&t.center1, self.inverse_solution, self.with_rotation)
    }

    fn search1(&mut self, ct: i32, sym: i32, maxl: i32, lm: i32, depth: usize) -> bool {
        if ct == 0 && maxl < 5 {
            return maxl == 0 && self.init2(sym, lm);
        }
        let c1t = &self.t.center1;
        let mut axis = 0;
        while axis < 27 {
            if axis == lm || axis == lm - 9 || axis == lm - 18 {
                axis += 3;
                continue;
            }
            for power in 0..3 {
                let m = axis + power;
                let ctx = c1t.ctsmv[ct as usize][c1t.symmove[sym as usize][m as usize] as usize];
                let prun = c1t.csprun[(ctx >> 6) as usize] as i32;
                if prun >= maxl {
                    if prun > maxl {
                        break;
                    }
                    continue;
                }
                let symx = c1t.symmult[sym as usize][(ctx & 0x3f) as usize];
                let ctx = ctx >> 6;
                self.move1[depth] = m;
                if self.search1(ctx, symx, maxl - 1, axis, depth + 1) {
                    return true;
                }
            }
            axis += 3;
        }
        false
    }

    fn init2(&mut self, mut sym: i32, _lm: i32) -> bool {
        let t = self.t;
        self.c1 = self.c;
        for i in 0..self.length1 as usize {
            self.c1.do_move(self.move1[i]);
        }
        let l1 = self.length1 as usize;
        match t.center1.finish[sym as usize] {
            0 => {
                self.c1.do_move(FW1);
                self.c1.do_move(BW3);
                self.move1[l1] = FW1;
                self.move1[l1 + 1] = BW3;
                self.add1 = true;
                sym = 19;
            }
            12869 => {
                self.c1.do_move(UW1);
                self.c1.do_move(DW3);
                self.move1[l1] = UW1;
                self.move1[l1 + 1] = DW3;
                self.add1 = true;
                sym = 34;
            }
            735470 => {
                self.add1 = false;
                sym = 0;
            }
            _ => {}
        }
        let center = self.c1.get_center().ct;
        let par = self.c1.get_edge().get_parity();
        self.ct2.set(&center, par);
        let s2ct = self.ct2.getct();
        let s2rl = self.ct2.getrl();
        let ctp = t.center2.ctprun[(s2ct * 70 + s2rl) as usize] as i32;

        self.c1.value = ctp + self.length1;
        self.c1.length1 = self.length1;
        self.c1.add1 = self.add1;
        self.c1.sym = sym;
        self.p1_sols_cnt += 1;

        let next = if self.p1sols.es.len() < PHASE2_ATTEMPTS {
            self.c1
        } else {
            let mut next = self.p1sols.poll();
            if next.value > self.c1.value {
                next = self.c1;
            }
            next
        };
        self.p1sols.offer(next);

        self.p1_sols_cnt == PHASE1_SOLUTIONS
    }

    fn search2(&mut self, ct: i32, rl: i32, maxl: i32, lm: i32, depth: usize) -> bool {
        let t = self.t;
        let c2t = &t.center2;
        if ct == 0 && c2t.ctprun[rl as usize] == 0 && maxl == 0 {
            return maxl == 0 && self.init3();
        }
        let mut m: i32 = 0;
        while m < 23 {
            if t.moves.ckmv2[lm as usize][m as usize] {
                m = t.moves.skip_axis2[m as usize];
                m += 1;
                continue;
            }
            let ctx = c2t.ctmv[ct as usize][m as usize] as i32;
            let rlx = c2t.rlmv[rl as usize][m as usize];
            let prun = c2t.ctprun[(ctx * 70 + rlx) as usize] as i32;
            if prun >= maxl {
                if prun > maxl {
                    m = t.moves.skip_axis2[m as usize];
                }
                m += 1;
                continue;
            }
            self.move2[depth] = MOVE2STD[m as usize];
            if self.search2(ctx, rlx, maxl - 1, m, depth + 1) {
                return true;
            }
            m += 1;
        }
        false
    }

    fn init3(&mut self) -> bool {
        let t = self.t;
        self.c2 = self.c1;
        for i in 0..self.length2 as usize {
            self.c2.do_move(self.move2[i]);
        }
        if !self.c2.check_edge() {
            return false;
        }
        let edge_cube = *self.c2.get_edge();
        let eparity = self.e12.set_cube(&edge_cube);
        let center = self.c2.get_center().ct;
        let cpar = self.c2.get_corner().get_parity();
        self.ct3.set(&center, eparity ^ cpar);
        let ct = self.ct3.getct();
        let _edge = self.e12.get(10);
        let prun = t.edge3.getprun(self.e12.getsym(&t.edge3));

        let a = &mut self.arr2[self.arr2idx];
        *a = self.c2;
        a.value = self.length1 + self.length2 + prun.max(t.center3.prun[ct as usize] as i32);
        a.length2 = self.length2;
        self.arr2idx += 1;

        self.arr2idx == self.arr2.len()
    }

    fn search3(&mut self, edge: i32, ct: i32, prun: i32, maxl: i32, lm: i32, depth: usize) -> bool {
        if maxl == 0 {
            return edge == 0 && ct == 0;
        }
        let t = self.t;
        let (c3t, e3t, mv) = (&t.center3, &t.edge3, &t.moves);
        self.tempe[depth].set_idx(edge);
        let mut m: i32 = 0;
        while m < 17 {
            if mv.ckmv3[lm as usize][m as usize] {
                m = mv.skip_axis3[m as usize];
                m += 1;
                continue;
            }
            let ctx = c3t.ctmove[ct as usize][m as usize] as i32;
            let prun1 = c3t.prun[ctx as usize] as i32;
            if prun1 >= maxl {
                if prun1 > maxl && m < 14 {
                    m = mv.skip_axis3[m as usize];
                }
                m += 1;
                continue;
            }
            let ep = self.tempe[depth].edge;
            let edgex = e3t.getmvrot(&ep, (m << 3) as usize, 10);

            let cord1x = edgex / N_RAW;
            let mut symcord1x = e3t.raw2sym[cord1x as usize];
            let symx = symcord1x & 0x7;
            symcord1x >>= 3;
            let cord2x = e3t.getmvrot(&ep, (m << 3 | symx) as usize, 10) % N_RAW;

            let prunx = e3t.getprun_with(symcord1x * N_RAW + cord2x, prun);
            if prunx >= maxl {
                if prunx > maxl && m < 14 {
                    m = mv.skip_axis3[m as usize];
                }
                m += 1;
                continue;
            }

            if self.search3(edgex, ctx, prunx, maxl - 1, m, depth + 1) {
                self.move3[depth] = m;
                return true;
            }
            m += 1;
        }
        false
    }
}
