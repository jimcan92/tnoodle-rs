//! Port of cs/threephase/Edge3.java: phase-3 edge (wing pairing) coordinate
//! and its 2-bit (depth mod 3) pruning table, built to depth 9 like Java.
use super::cubes::EdgeCube;

pub(crate) const N_SYM: usize = 1538;
pub(crate) const N_RAW: i32 = 20160;
pub(crate) const N_EPRUN: usize = N_SYM * N_RAW as usize;
pub(crate) const MAX_DEPTH: i32 = 10;

const SYMINV: [i32; 8] = [0, 1, 6, 3, 4, 5, 2, 7];
/// Edge3.factX = {1, 1, 2/2, 6/2, ..., 12!/2}.
const FACT_X: [i32; 13] = [
    1, 1, 1, 3, 12, 60, 360, 2520, 20160, 181440, 1814400, 19958400, 239500800,
];
const FULL_EDGE_MAP: [usize; 12] = [0, 2, 4, 6, 1, 3, 7, 5, 8, 9, 10, 11];

pub(crate) struct Edge3Tables {
    pub eprun: Vec<i32>,
    pub sym2raw: Vec<i32>,
    pub symstate: Vec<u16>,
    pub raw2sym: Vec<i32>,
    pub mvrot: [[i32; 12]; 160],
    pub mvroto: [[i32; 12]; 160],
}

#[derive(Clone, Copy)]
pub(crate) struct Edge3 {
    pub edge: [i32; 12],
    edgeo: [i32; 12],
    temp: [i32; 12],
    is_std: bool,
}

impl Default for Edge3 {
    /// `new Edge3()`: edge and edgeo all zero, isStd = true (temp unallocated).
    fn default() -> Self {
        Self {
            edge: [0; 12],
            edgeo: [0; 12],
            temp: [0; 12],
            is_std: true,
        }
    }
}

#[inline]
fn get_pruning(table: &[i32], index: usize) -> i32 {
    (table[index >> 4] >> ((index & 0xf) << 1)) & 0x3
}

#[inline]
fn set_pruning(table: &mut [i32], index: usize, value: i32) {
    table[index >> 4] ^= (0x3 ^ value).wrapping_shl(((index & 0xf) << 1) as u32);
}

impl Edge3Tables {
    /// Edge3.getmvrot (64-bit variant).
    #[inline]
    pub fn getmvrot(&self, ep: &[i32; 12], mr_idx: usize, end: usize) -> i32 {
        let movo = &self.mvroto[mr_idx];
        let mov = &self.mvrot[mr_idx];
        let mut idx: i32 = 0;
        let mut val: i64 = 0xba9876543210;
        for i in 0..end {
            let v = movo[ep[mov[i] as usize] as usize] << 2;
            idx *= 12 - i as i32;
            idx += ((val >> v) & 0xf) as i32;
            val = val.wrapping_sub(0x111111111110i64.wrapping_shl(v as u32));
        }
        idx
    }

    /// Edge3.getprun(edge, prun)
    #[inline]
    pub fn getprun_with(&self, edge: i32, prun: i32) -> i32 {
        let depm3 = get_pruning(&self.eprun, edge as usize);
        if depm3 == 0x3 {
            return MAX_DEPTH;
        }
        (depm3 - prun + 16) % 3 + prun - 1
    }

    /// Edge3.getprun(edge): exact distance by walking down the table.
    pub fn getprun(&self, mut edge: i32) -> i32 {
        let mut e = Edge3::default();
        let mut depth = 0;
        let mut depm3 = get_pruning(&self.eprun, edge as usize);
        if depm3 == 0x3 {
            return MAX_DEPTH;
        }
        while edge != 0 {
            if depm3 == 0 {
                depm3 = 2;
            } else {
                depm3 -= 1;
            }
            let symcord1 = edge / N_RAW;
            let cord1 = self.sym2raw[symcord1 as usize];
            let cord2 = edge % N_RAW;
            e.set_idx(cord1 * N_RAW + cord2);
            for m in 0..17usize {
                let cord1x = self.getmvrot(&e.edge, m << 3, 4);
                let mut symcord1x = self.raw2sym[cord1x as usize];
                let symx = (symcord1x & 0x7) as usize;
                symcord1x >>= 3;
                let cord2x = self.getmvrot(&e.edge, m << 3 | symx, 10) % N_RAW;
                let idx = symcord1x * N_RAW + cord2x;
                if get_pruning(&self.eprun, idx as usize) == depm3 {
                    depth += 1;
                    edge = idx;
                    break;
                }
            }
        }
        depth
    }
}

impl Edge3 {
    /// int getsym(): mutates self (rotation) like Java.
    pub fn getsym(&mut self, t: &Edge3Tables) -> i32 {
        let cord1x = self.get(4);
        let mut symcord1x = t.raw2sym[cord1x as usize];
        let symx = symcord1x & 0x7;
        symcord1x >>= 3;
        self.rotate(symx);
        let cord2x = self.get(10) % N_RAW;
        symcord1x * N_RAW + cord2x
    }

    /// int set(EdgeCube c): leaves edgeo and isStd untouched, like Java.
    pub fn set_cube(&mut self, c: &EdgeCube) -> i32 {
        for i in 0..12 {
            self.temp[i] = i as i32;
            self.edge[i] = c.ep[FULL_EDGE_MAP[i] + 12] as i32 % 12;
        }
        let mut parity = 1; // because of FullEdgeMap
        for i in 0..12 {
            while self.edge[i] != i as i32 {
                let t = self.edge[i] as usize;
                self.edge[i] = self.edge[t];
                self.edge[t] = t as i32;
                self.temp.swap(i, t);
                parity ^= 1;
            }
        }
        for i in 0..12 {
            self.edge[i] = self.temp[(c.ep[FULL_EDGE_MAP[i]] as i32 % 12) as usize];
        }
        parity
    }

    /// void set(Edge3 e): temp is not copied.
    pub fn set_from(&mut self, e: &Edge3) {
        self.edge = e.edge;
        self.edgeo = e.edgeo;
        self.is_std = e.is_std;
    }

    fn std(&mut self) {
        for i in 0..12 {
            self.temp[self.edgeo[i] as usize] = i as i32;
        }
        for i in 0..12 {
            self.edge[i] = self.temp[self.edge[i] as usize];
            self.edgeo[i] = i as i32;
        }
        self.is_std = true;
    }

    pub fn get(&mut self, end: usize) -> i32 {
        if !self.is_std {
            self.std();
        }
        let mut idx: i32 = 0;
        let mut val: i64 = 0xba9876543210;
        for i in 0..end {
            let v = self.edge[i] << 2;
            idx *= 12 - i as i32;
            idx += ((val >> v) & 0xf) as i32;
            val = val.wrapping_sub(0x111111111110i64.wrapping_shl(v as u32));
        }
        idx
    }

    /// void set(int idx) (64-bit variant).
    pub fn set_idx(&mut self, mut idx: i32) {
        let mut val: i64 = 0xba9876543210;
        let mut parity = 0;
        for i in 0..11 {
            let p = FACT_X[11 - i];
            let mut v = idx / p;
            idx %= p;
            parity ^= v;
            v <<= 2;
            self.edge[i] = ((val >> v) & 0xf) as i32;
            let m = (1i64 << v) - 1;
            val = (val & m) + ((val >> 4) & !m);
        }
        if (parity & 1) == 0 {
            self.edge[11] = val as i32;
        } else {
            self.edge[11] = self.edge[10];
            self.edge[10] = val as i32;
        }
        for i in 0..12 {
            self.edgeo[i] = i as i32;
        }
        self.is_std = true;
    }

    fn do_move(&mut self, i: i32) {
        self.is_std = false;
        let (e, o) = (&mut self.edge, &mut self.edgeo);
        match i {
            0 => {
                circle(e, 0, 4, 1, 5);
                circle(o, 0, 4, 1, 5);
            }
            1 => {
                swap4(e, 0, 4, 1, 5);
                swap4(o, 0, 4, 1, 5);
            }
            2 => {
                circle(e, 0, 5, 1, 4);
                circle(o, 0, 5, 1, 4);
            }
            3 => {
                swap4(e, 5, 10, 6, 11);
                swap4(o, 5, 10, 6, 11);
            }
            4 => {
                circle(e, 0, 11, 3, 8);
                circle(o, 0, 11, 3, 8);
            }
            5 => {
                swap4(e, 0, 11, 3, 8);
                swap4(o, 0, 11, 3, 8);
            }
            6 => {
                circle(e, 0, 8, 3, 11);
                circle(o, 0, 8, 3, 11);
            }
            7 => {
                circle(e, 2, 7, 3, 6);
                circle(o, 2, 7, 3, 6);
            }
            8 => {
                swap4(e, 2, 7, 3, 6);
                swap4(o, 2, 7, 3, 6);
            }
            9 => {
                circle(e, 2, 6, 3, 7);
                circle(o, 2, 6, 3, 7);
            }
            10 => {
                swap4(e, 4, 8, 7, 9);
                swap4(o, 4, 8, 7, 9);
            }
            11 => {
                circle(e, 1, 9, 2, 10);
                circle(o, 1, 9, 2, 10);
            }
            12 => {
                swap4(e, 1, 9, 2, 10);
                swap4(o, 1, 9, 2, 10);
            }
            13 => {
                circle(e, 1, 10, 2, 9);
                circle(o, 1, 10, 2, 9);
            }
            14 => {
                swap4(e, 0, 4, 1, 5);
                swap4(o, 0, 4, 1, 5);
                e.swap(9, 11);
                o.swap(8, 10);
            }
            15 => {
                swap4(e, 5, 10, 6, 11);
                swap4(o, 5, 10, 6, 11);
                e.swap(1, 3);
                o.swap(0, 2);
            }
            16 => {
                swap4(e, 0, 11, 3, 8);
                swap4(o, 0, 11, 3, 8);
                e.swap(5, 7);
                o.swap(4, 6);
            }
            17 => {
                swap4(e, 2, 7, 3, 6);
                swap4(o, 2, 7, 3, 6);
                e.swap(8, 10);
                o.swap(9, 11);
            }
            18 => {
                swap4(e, 4, 8, 7, 9);
                swap4(o, 4, 8, 7, 9);
                e.swap(0, 2);
                o.swap(1, 3);
            }
            19 => {
                swap4(e, 1, 9, 2, 10);
                swap4(o, 1, 9, 2, 10);
                e.swap(4, 6);
                o.swap(5, 7);
            }
            _ => {}
        }
    }

    fn rot(&mut self, r: i32) {
        self.is_std = false;
        match r {
            0 => {
                self.do_move(14);
                self.do_move(17);
            }
            1 => {
                self.circlex(11, 5, 10, 6); // r
                self.circlex(5, 10, 6, 11);
                self.circlex(1, 2, 3, 0);
                self.circlex(4, 9, 7, 8); // l'
                self.circlex(8, 4, 9, 7);
                self.circlex(0, 1, 2, 3);
            }
            2 => {
                self.swapx(4, 5);
                self.swapx(5, 4);
                self.swapx(11, 8);
                self.swapx(8, 11);
                self.swapx(7, 6);
                self.swapx(6, 7);
                self.swapx(9, 10);
                self.swapx(10, 9);
                self.swapx(1, 1);
                self.swapx(0, 0);
                self.swapx(3, 3);
                self.swapx(2, 2);
            }
            _ => {}
        }
    }

    pub fn rotate(&mut self, mut r: i32) {
        while r >= 2 {
            r -= 2;
            self.rot(1);
            self.rot(2);
        }
        if r != 0 {
            self.rot(0);
        }
    }

    fn swapx(&mut self, x: usize, y: usize) {
        std::mem::swap(&mut self.edge[x], &mut self.edgeo[y]);
    }

    fn circlex(&mut self, a: usize, b: usize, c: usize, d: usize) {
        let temp = self.edgeo[d];
        self.edgeo[d] = self.edge[c];
        self.edge[c] = self.edgeo[b];
        self.edgeo[b] = self.edge[a];
        self.edge[a] = temp;
    }
}

#[inline]
fn circle(arr: &mut [i32; 12], a: usize, b: usize, c: usize, d: usize) {
    let temp = arr[d];
    arr[d] = arr[c];
    arr[c] = arr[b];
    arr[b] = arr[a];
    arr[a] = temp;
}

#[inline]
fn swap4(arr: &mut [i32; 12], a: usize, b: usize, c: usize, d: usize) {
    arr.swap(a, c);
    arr.swap(b, d);
}

pub(crate) fn build() -> Edge3Tables {
    let mut t = Edge3Tables {
        eprun: vec![-1i32; N_EPRUN / 16],
        sym2raw: vec![0; N_SYM],
        symstate: vec![0; N_SYM],
        raw2sym: vec![0; 11880],
        mvrot: [[0; 12]; 160],
        mvroto: [[0; 12]; 160],
    };
    // initMvrot
    let mut e = Edge3::default();
    for m in 0..20 {
        for r in 0..8 {
            e.set_idx(0);
            e.do_move(m);
            e.rotate(r);
            t.mvrot[(m << 3 | r) as usize] = e.edge;
            e.std();
            t.mvroto[(m << 3 | r) as usize] = e.temp;
        }
    }
    // initRaw2Sym
    let mut e = Edge3::default();
    let mut occ = vec![0u8; 11880 / 8];
    let mut count = 0usize;
    for i in 0..11880usize {
        if (occ[i >> 3] & (1 << (i & 7))) == 0 {
            e.set_idx(i as i32 * FACT_X[8]);
            for j in 0..8 {
                let idx = e.get(4) as usize;
                if idx == i {
                    t.symstate[count] |= 1 << j;
                }
                occ[idx >> 3] |= 1 << (idx & 7);
                t.raw2sym[idx] = (count as i32) << 3 | SYMINV[j as usize];
                e.rot(0);
                if j % 2 == 1 {
                    e.rot(1);
                    e.rot(2);
                }
            }
            t.sym2raw[count] = i as i32;
            count += 1;
        }
    }
    debug_assert_eq!(count, N_SYM);
    create_prun(&mut t);
    t
}

fn create_prun(t: &mut Edge3Tables) {
    let mut e = Edge3::default();
    let mut f = Edge3::default();
    let mut g = Edge3::default();
    let mut depth: i32 = 0;
    let mut done: usize = 1;
    set_pruning(&mut t.eprun, 0, 0);
    while done != N_EPRUN {
        let inv = depth > 9;
        let depm3 = depth % 3;
        let dep1m3 = (depth + 1) % 3;
        let find = if inv { 0x3 } else { depm3 };
        let chk = if inv { depm3 } else { 0x3 };
        if depth >= MAX_DEPTH - 1 {
            break;
        }
        let mut i_ = 0usize;
        while i_ < N_EPRUN {
            let mut val = t.eprun[i_ >> 4];
            if !inv && val == -1 {
                i_ += 16;
                continue;
            }
            for i in i_..i_ + 16 {
                if (val & 0x3) != find {
                    val >>= 2;
                    continue;
                }
                let symcord1 = i / N_RAW as usize;
                let cord1 = t.sym2raw[symcord1];
                let cord2 = (i % N_RAW as usize) as i32;
                e.set_idx(cord1 * N_RAW + cord2);
                for m in 0..17usize {
                    let cord1x = t.getmvrot(&e.edge, m << 3, 4);
                    let mut symcord1x = t.raw2sym[cord1x as usize];
                    let symx = symcord1x & 0x7;
                    symcord1x >>= 3;
                    let cord2x = t.getmvrot(&e.edge, m << 3 | symx as usize, 10) % N_RAW;
                    let idx = (symcord1x * N_RAW + cord2x) as usize;
                    if get_pruning(&t.eprun, idx) != chk {
                        continue;
                    }
                    set_pruning(&mut t.eprun, if inv { i } else { idx }, dep1m3);
                    done += 1;
                    if inv {
                        break;
                    }
                    let mut sym_state = t.symstate[symcord1x as usize];
                    if sym_state == 1 {
                        continue;
                    }
                    f.set_from(&e);
                    f.do_move(m as i32);
                    f.rotate(symx);
                    let mut j = 1;
                    loop {
                        sym_state >>= 1;
                        if sym_state == 0 {
                            break;
                        }
                        if (sym_state & 1) == 1 {
                            g.set_from(&f);
                            g.rotate(j);
                            let idxx =
                                symcord1x as usize * N_RAW as usize + (g.get(10) % N_RAW) as usize;
                            if get_pruning(&t.eprun, idxx) == chk {
                                set_pruning(&mut t.eprun, idxx, dep1m3);
                                done += 1;
                            }
                        }
                        j += 1;
                    }
                }
                val >>= 2;
            }
            i_ += 16;
        }
        depth += 1;
    }
}
