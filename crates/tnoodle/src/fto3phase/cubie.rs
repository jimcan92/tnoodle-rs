//! Port of levigibson.fto3phase.FtoCubie: array model of the FTO plus the
//! compact index packing used by every phase.
use super::coord::{
    ALL_CORNER_ORIENTATION_SIZE, ALL_CORNER_PERMUTATION_SIZE, ALL_EDGES_SIZE, ALL_TRIANGLE_SIZE,
    G1_EDGES_SIZE, G1_TRIANGLES_SIZE, G2_EDGES_SIZE, G2_TRIANGLES_SIZE, G2_TRIPLE_SIZE,
    G3_EDGE_SIZE,
};
use super::util::{is_parity, n_cr, pack_perm, pack_subset, pow, unpack_perm, unpack_subset};
use crate::rng::JavaRandom;
use std::sync::OnceLock;

// Moves
pub const R: i32 = 0;
pub const RP: i32 = 1;
pub const L: i32 = 2;
pub const LP: i32 = 3;
pub const B: i32 = 4;
pub const BP: i32 = 5;
pub const U: i32 = 6;
pub const UP: i32 = 7;
pub const D: i32 = 8;
pub const DP: i32 = 9;
pub const F: i32 = 10;
pub const FP: i32 = 11;
pub const BR: i32 = 12;
pub const BRP: i32 = 13;
pub const BL: i32 = 14;
pub const BLP: i32 = 15;

// Triangle ordinals (RLBD orbit)
const TOD: i32 = 3;

// Triangle indices, UFBrBl orbit
const TIUBL: usize = 0;
const TIUBR: usize = 1;
const TIUF: usize = 2;
const TIFU: usize = 3;
const TIFBR: usize = 4;
const TIFBL: usize = 5;
const TIBRU: usize = 6;
const TIBRBL: usize = 7;
const TIBRF: usize = 8;
const TIBLU: usize = 9;
const TIBLF: usize = 10;
const TIBLBR: usize = 11;
// Triangle indices, RLBD orbit
const TIRL: usize = 0;
const TIRB: usize = 1;
const TIRD: usize = 2;
const TILB: usize = 3;
const TILR: usize = 4;
const TILD: usize = 5;
const TIBR: usize = 6;
const TIBL: usize = 7;
const TIBD: usize = 8;
const TIDR: usize = 9;
const TIDL: usize = 10;
const TIDB: usize = 11;

// Edges
const EUB: i32 = 0;
const EUR: i32 = 1;
const EUL: i32 = 2;
const EFL: i32 = 3;
const EFR: i32 = 4;
const ERBR: i32 = 5;
const EBRB: i32 = 6;
const EBLB: i32 = 7;
const ELBL: i32 = 8;
const EDF: i32 = 9;
const EDBR: i32 = 10;
const EDBL: i32 = 11;

// Corners
const CUF: usize = 0;
const CUBR: usize = 1;
const CUBL: usize = 2;
const CDL: usize = 3;
const CDR: usize = 4;
const CDB: usize = 5;

// TOB = 2, TOR = 0, TOL = 1
const G2_EDGE_COLORS: [i32; 9] = [2, 0, 1, 1, 0, 0, 2, 2, 1];
const G2_EDGE_NORM: [i32; 9] = [0, 0, 0, 1, 1, 2, 1, 2, 2];
const G2_EDGE_NORM_INV: [[i32; 3]; 3] = [[EUR, EFR, ERBR], [EUL, EFL, ELBL], [EUB, EBRB, EBLB]];

const G3_EDGES: [[i32; 3]; 4] = [
    [EUB, EBRB, EBLB],
    [EUR, EFR, ERBR],
    [EUL, ELBL, EFL],
    [EDF, EDBR, EDBL],
];

// [triple color][corner]: 0/1 = which side the color is on, -1 = not on it.
const CORNER_TRIPLE_COLOR_LOOKUP: [[i32; 6]; 4] = [
    [0, 0, 0, -1, -1, -1],
    [1, -1, -1, 0, 1, -1],
    [-1, 1, -1, -1, 0, 1],
    [-1, -1, 1, 1, -1, 0],
];

const ALL_TRIANGLES_INDEX_COEFFICIENTS: [i32; 3] = [n_cr(9, 3) * n_cr(6, 3), n_cr(6, 3), 1];
const G2_TRIPLE_CORNER_SIZE: i32 = n_cr(6, 3) * pow(2, 3);
const G2_TRIPLE_TRIANGLES_SIZE: i32 = n_cr(12, 3);

#[derive(Clone, Copy, Debug, Default)]
struct MoveEffect {
    co: [i32; 6],
    cp: [usize; 6],
    tp_u: [usize; 12],
    tp_r: [usize; 12],
    ep: [usize; 12],
}

fn e(x: [i32; 12]) -> [usize; 12] {
    x.map(|v| v as usize)
}

fn move_effects() -> &'static [MoveEffect; 16] {
    static EFFECTS: OnceLock<[MoveEffect; 16]> = OnceLock::new();
    EFFECTS.get_or_init(|| {
        let mut m = [MoveEffect::default(); 16];
        m[R as usize] = MoveEffect {
            cp: [CDR, CUF, CUBL, CDL, CUBR, CDB],
            co: [1, 1, 0, 0, 0, 0],
            ep: e([
                EUB, EFR, EUL, EFL, ERBR, EUR, EBRB, EBLB, ELBL, EDF, EDBR, EDBL,
            ]),
            tp_u: [
                TIUBL, TIFU, TIFBR, TIBRF, TIBRU, TIFBL, TIUF, TIBRBL, TIUBR, TIBLU, TIBLF, TIBLBR,
            ],
            tp_r: [
                TIRD, TIRL, TIRB, TILB, TILR, TILD, TIBR, TIBL, TIBD, TIDR, TIDL, TIDB,
            ],
        };
        m[L as usize] = MoveEffect {
            cp: [CUBL, CUBR, CDL, CUF, CDR, CDB],
            co: [1, 0, 1, 0, 0, 0],
            ep: e([
                EUB, EUR, ELBL, EUL, EFR, ERBR, EBRB, EBLB, EFL, EDF, EDBR, EDBL,
            ]),
            tp_u: [
                TIBLF, TIUBR, TIBLU, TIUBL, TIFBR, TIUF, TIBRU, TIBRBL, TIBRF, TIFBL, TIFU, TIBLBR,
            ],
            tp_r: [
                TIRL, TIRB, TIRD, TILD, TILB, TILR, TIBR, TIBL, TIBD, TIDR, TIDL, TIDB,
            ],
        };
        m[B as usize] = MoveEffect {
            cp: [CUF, CDB, CUBR, CDL, CDR, CUBL],
            co: [0, 1, 1, 0, 0, 0],
            ep: e([
                EBRB, EUR, EUL, EFL, EFR, ERBR, EBLB, EUB, ELBL, EDF, EDBR, EDBL,
            ]),
            tp_u: [
                TIBRU, TIBRBL, TIUF, TIFU, TIFBR, TIFBL, TIBLBR, TIBLU, TIBRF, TIUBR, TIBLF, TIUBL,
            ],
            tp_r: [
                TIRL, TIRB, TIRD, TILB, TILR, TILD, TIBD, TIBR, TIBL, TIDR, TIDL, TIDB,
            ],
        };
        m[D as usize] = MoveEffect {
            cp: [CUF, CUBR, CUBL, CDB, CDL, CDR],
            co: [0, 0, 0, 0, 0, 0],
            ep: e([
                EUB, EUR, EUL, EFL, EFR, ERBR, EBRB, EBLB, ELBL, EDBL, EDF, EDBR,
            ]),
            tp_u: [
                TIUBL, TIUBR, TIUF, TIFU, TIBLF, TIBLBR, TIBRU, TIFBR, TIFBL, TIBLU, TIBRBL, TIBRF,
            ],
            tp_r: [
                TIRL, TIRB, TIRD, TILB, TILR, TILD, TIBR, TIBL, TIBD, TIDL, TIDB, TIDR,
            ],
        };
        m[U as usize] = MoveEffect {
            cp: [CUBR, CUBL, CUF, CDL, CDR, CDB],
            co: [0, 0, 0, 0, 0, 0],
            ep: e([
                EUL, EUB, EUR, EFL, EFR, ERBR, EBRB, EBLB, ELBL, EDF, EDBR, EDBL,
            ]),
            tp_u: [
                TIUF, TIUBL, TIUBR, TIFU, TIFBR, TIFBL, TIBRU, TIBRBL, TIBRF, TIBLU, TIBLF, TIBLBR,
            ],
            tp_r: [
                TIBR, TIBL, TIRD, TIRL, TIRB, TILD, TILB, TILR, TIBD, TIDR, TIDL, TIDB,
            ],
        };
        m[F as usize] = MoveEffect {
            cp: [CDL, CUBR, CUBL, CDR, CUF, CDB],
            co: [1, 0, 0, 1, 0, 0],
            ep: e([
                EUB, EUR, EUL, EDF, EFL, ERBR, EBRB, EBLB, ELBL, EFR, EDBR, EDBL,
            ]),
            tp_u: [
                TIUBL, TIUBR, TIUF, TIFBL, TIFU, TIFBR, TIBRU, TIBRBL, TIBRF, TIBLU, TIBLF, TIBLBR,
            ],
            tp_r: [
                TILD, TIRB, TILR, TILB, TIDL, TIDR, TIBR, TIBL, TIBD, TIRL, TIRD, TIDB,
            ],
        };
        m[BR as usize] = MoveEffect {
            cp: [CUF, CDR, CUBL, CDL, CDB, CUBR],
            co: [0, 1, 0, 0, 1, 0],
            ep: e([
                EUB, EUR, EUL, EFL, EFR, EDBR, ERBR, EBLB, ELBL, EDF, EBRB, EDBL,
            ]),
            tp_u: [
                TIUBL, TIUBR, TIUF, TIFU, TIFBR, TIFBL, TIBRF, TIBRU, TIBRBL, TIBLU, TIBLF, TIBLBR,
            ],
            tp_r: [
                TIRL, TIDR, TIDB, TILB, TILR, TILD, TIRD, TIBL, TIRB, TIBD, TIDL, TIBR,
            ],
        };
        m[BL as usize] = MoveEffect {
            cp: [CUF, CUBR, CDB, CUBL, CDR, CDL],
            co: [0, 0, 1, 0, 0, 1],
            ep: e([
                EUB, EUR, EUL, EFL, EFR, ERBR, EBRB, EDBL, EBLB, EDF, EDBR, ELBL,
            ]),
            tp_u: [
                TIUBL, TIUBR, TIUF, TIFU, TIFBR, TIFBL, TIBRU, TIBRBL, TIBRF, TIBLBR, TIBLU, TIBLF,
            ],
            tp_r: [
                TIRL, TIRB, TIRD, TIBD, TILR, TIBL, TIBR, TIDB, TIDL, TIDR, TILB, TILD,
            ],
        };
        // Inverse moves invert the cycles.
        for mv in (1..16).step_by(2) {
            let normal = m[mv - 1];
            let mut inverse = MoveEffect::default();
            for i in 0..6 {
                inverse.cp[normal.cp[i]] = i;
            }
            for i in 0..6 {
                inverse.co[i] = normal.co[inverse.cp[i]];
            }
            for i in 0..12 {
                inverse.ep[normal.ep[i]] = i;
                inverse.tp_u[normal.tp_u[i]] = i;
                inverse.tp_r[normal.tp_r[i]] = i;
            }
            m[mv] = inverse;
        }
        m
    })
}

/// FtoCubie. Unset slots hold -1 (and -1 ^ co for orientation), as in Java.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FtoCubie {
    corner_perm: [i32; 6],
    corner_ori: [i32; 6],
    edges: [i32; 12],
    triangles_ufbrbl: [i32; 12],
    triangles_rlbd: [i32; 12],
}

impl Default for FtoCubie {
    fn default() -> Self {
        Self::new()
    }
}

impl FtoCubie {
    /// Solved FTO.
    pub fn new() -> Self {
        let tri: [i32; 12] = std::array::from_fn(|i| i as i32 / 3);
        Self {
            corner_perm: std::array::from_fn(|i| i as i32),
            corner_ori: [0; 6],
            edges: std::array::from_fn(|i| i as i32),
            triangles_ufbrbl: tri,
            triangles_rlbd: tri,
        }
    }

    /// turn(): mutate the state.
    pub fn turn(&mut self, mv: i32) {
        *self = self.turned(mv);
    }

    /// turnInto(): the state after `mv`, leaving self untouched.
    pub fn turned(&self, mv: i32) -> Self {
        let c = &move_effects()[mv as usize];
        let mut out = *self;
        for i in 0..6 {
            out.corner_perm[i] = self.corner_perm[c.cp[i]];
            out.corner_ori[i] = self.corner_ori[c.cp[i]] ^ c.co[i];
        }
        for i in 0..12 {
            out.edges[i] = self.edges[c.ep[i]];
            out.triangles_ufbrbl[i] = self.triangles_ufbrbl[c.tp_u[i]];
            out.triangles_rlbd[i] = self.triangles_rlbd[c.tp_r[i]];
        }
        out
    }

    /// randomCube(Random).
    pub fn random_cube(r: &mut dyn JavaRandom) -> Self {
        let mut fto = Self::new();
        fto.set_all_edges(r.next_int_bound(ALL_EDGES_SIZE));
        fto.set_all_corner_orientation(r.next_int_bound(ALL_CORNER_ORIENTATION_SIZE));
        fto.set_all_corner_permutation(r.next_int_bound(ALL_CORNER_PERMUTATION_SIZE));
        fto.set_all_triangles(r.next_int_bound(ALL_TRIANGLE_SIZE), 0);
        fto.set_all_triangles(r.next_int_bound(ALL_TRIANGLE_SIZE), 1);
        fto
    }

    /// applyMovesInto(): a copy with `moves` applied.
    pub fn apply_moves(&self, moves: &[i32]) -> Self {
        let mut out = *self;
        for &m in moves {
            out.turn(m);
        }
        out
    }

    pub fn pack_all_edges(&self) -> i32 {
        pack_perm(&self.edges, true)
    }
    pub fn set_all_edges(&mut self, idx: i32) {
        assert!(
            (0..ALL_EDGES_SIZE).contains(&idx),
            "Index {idx} out of range"
        );
        unpack_perm(&mut self.edges, idx, true);
    }
    pub fn pack_all_corner_permutation(&self) -> i32 {
        pack_perm(&self.corner_perm, true)
    }
    pub fn set_all_corner_permutation(&mut self, idx: i32) {
        assert!(
            (0..ALL_CORNER_PERMUTATION_SIZE).contains(&idx),
            "Index {idx} out of range"
        );
        unpack_perm(&mut self.corner_perm, idx, true);
    }
    pub fn pack_all_corner_orientation(&self) -> i32 {
        let mut index = 0;
        for i in 0..5 {
            index |= self.corner_ori[i] << i;
        }
        index
    }
    pub fn set_all_corner_orientation(&mut self, idx: i32) {
        assert!(
            (0..ALL_CORNER_ORIENTATION_SIZE).contains(&idx),
            "Index {idx} out of range"
        );
        for i in 0..5 {
            self.corner_ori[i] = (idx >> i) & 1;
        }
        self.corner_ori[5] = idx.count_ones() as i32 % 2;
    }

    /// packAllTriangles(orbit): 0 = UFBrBl, 1 = RLBD.
    pub fn pack_all_triangles(&self, orbit: i32) -> i32 {
        assert!(orbit == 0 || orbit == 1, "Orbit must be 0 or 1");
        let triangles = if orbit == 1 {
            &self.triangles_rlbd
        } else {
            &self.triangles_ufbrbl
        };
        let mut used = [false; 12];
        let mut loc = [[0i32; 3]; 3];
        for xo in 0..3 {
            let mut found = 0;
            let mut passed = 0;
            for i in 0..12 {
                if triangles[i] == xo as i32 {
                    loc[xo][found] = passed;
                    found += 1;
                    used[i] = true;
                    passed += 1;
                } else if !used[i] {
                    passed += 1;
                }
            }
            assert_eq!(found, 3, "Expected found=3");
        }
        pack_subset(&loc[0]) * ALL_TRIANGLES_INDEX_COEFFICIENTS[0]
            + pack_subset(&loc[1]) * ALL_TRIANGLES_INDEX_COEFFICIENTS[1]
            + pack_subset(&loc[2]) * ALL_TRIANGLES_INDEX_COEFFICIENTS[2]
    }

    pub fn set_all_triangles(&mut self, idx: i32, orbit: i32) {
        assert!(
            (0..ALL_TRIANGLE_SIZE).contains(&idx),
            "Index {idx} out of range"
        );
        assert!(orbit == 0 || orbit == 1, "Orbit must be 0 or 1");
        let triangles = if orbit == 1 {
            &mut self.triangles_rlbd
        } else {
            &mut self.triangles_ufbrbl
        };
        let mut loc = [[0i32; 3]; 3];
        let mut remaining = idx;
        for color in 0..3 {
            let coefficient = ALL_TRIANGLES_INDEX_COEFFICIENTS[color];
            let digit = remaining / coefficient;
            unpack_subset(&mut loc[color], digit);
            remaining -= coefficient * digit;
        }
        triangles.fill(3);
        for color in 0..3 {
            let mut nz = 0;
            let mut li = 0;
            for i in 0..12 {
                if triangles[i] < color as i32 {
                    continue;
                }
                if li < 3 && nz == loc[color][li] {
                    triangles[i] = color as i32;
                    li += 1;
                }
                nz += 1;
            }
        }
    }

    pub fn g1_pack_edges(&self) -> i32 {
        let mut loc = [0i32; 3];
        let mut perm = [0i32; 3];
        let mut count = 0;
        for i in 0..12 {
            if self.edges[i] >= EDF {
                loc[count] = i as i32;
                perm[count] = self.edges[i] - EDF;
                count += 1;
            }
        }
        assert_eq!(count, 3, "Expected 3 D-face edges");
        let parity = i32::from(is_parity(&perm));
        pack_subset(&loc) * 2 + parity
    }

    pub fn g1_set_edges(&mut self, idx: i32) {
        assert!(
            (0..G1_EDGES_SIZE).contains(&idx),
            "Index {idx} out of range"
        );
        let loc_idx = idx / 2;
        let parity = idx % 2;
        let mut loc = [0i32; 3];
        let mut perm = [EDF, EDBR, EDBL];
        if parity == 1 {
            perm.swap(1, 2);
        }
        unpack_subset(&mut loc, loc_idx);
        self.edges.fill(-1);
        for i in 0..3 {
            self.edges[loc[i] as usize] = perm[i];
        }
    }

    pub fn g1_pack_triangles(&self) -> i32 {
        let mut idx = [0i32; 3];
        let mut count = 0;
        for i in 0..12 {
            if self.triangles_rlbd[i] == TOD {
                idx[count] = i as i32;
                count += 1;
            }
        }
        assert_eq!(count, 3, "Less than 3 d-layer triangles");
        pack_subset(&idx)
    }

    pub fn g1_set_triangles(&mut self, idx: i32) {
        assert!(
            (0..G1_TRIANGLES_SIZE).contains(&idx),
            "Index {idx} out of range"
        );
        let mut loc = [0i32; 3];
        unpack_subset(&mut loc, idx);
        self.triangles_rlbd.fill(-1);
        for i in 0..3 {
            self.triangles_rlbd[loc[i] as usize] = TOD;
        }
    }

    pub fn g2_pack_edges(&self) -> i32 {
        for i in 0..9 {
            assert!(self.edges[i] <= 8, "Edges not in phase 1");
        }
        let mut used = [false; 9];
        let mut loc = [[0i32; 3]; 2];
        let mut perm = [[0i32; 3]; 2];
        for xo in 0..2 {
            let mut found = 0;
            let mut passed = 0;
            for i in 0..9 {
                let edge = self.edges[i] as usize;
                if G2_EDGE_COLORS[edge] == xo as i32 {
                    perm[xo][found] = G2_EDGE_NORM[edge];
                    loc[xo][found] = passed;
                    found += 1;
                    used[i] = true;
                    passed += 1;
                } else if !used[i] {
                    passed += 1;
                }
            }
            assert_eq!(found, 3, "Expected found=3");
        }
        let parity = [
            i32::from(is_parity(&perm[0])),
            i32::from(is_parity(&perm[1])),
        ];
        let subset_index = pack_subset(&loc[1]) + pack_subset(&loc[0]) * n_cr(6, 3);
        let parity_index = parity[1] * 2 + parity[0];
        subset_index * 4 + parity_index
    }

    pub fn g2_set_edges(&mut self, idx: i32) {
        assert!(
            (0..G2_EDGES_SIZE).contains(&idx),
            "Index {idx} out of range"
        );
        let subset_index = idx / 4;
        let parity_index = idx % 4;
        let mut loc = [[0i32; 3]; 2];
        let mut perm = [[0i32; 3]; 2];
        let parity = [parity_index & 1, (parity_index >> 1) & 1];
        unpack_subset(&mut loc[0], subset_index / n_cr(6, 3));
        unpack_subset(&mut loc[1], subset_index % n_cr(6, 3));
        for i in 0..2 {
            perm[i] = G2_EDGE_NORM_INV[i];
            if parity[i] == 1 {
                perm[i].swap(1, 2);
            }
        }
        let edges = &mut self.edges;
        edges.fill(-1);
        edges[EDF as usize] = EDF;
        edges[EDBL as usize] = EDBL;
        edges[EDBR as usize] = EDBR;
        for i in 0..3 {
            edges[loc[0][i] as usize] = perm[0][i];
        }
        let mut nz = 0;
        let mut li = 0;
        for i in 0..9 {
            if edges[i] != -1 {
                continue;
            }
            if li < 3 && nz == loc[1][li] {
                edges[i] = perm[1][li];
                li += 1;
            }
            nz += 1;
        }
        let mut bloc = [0usize; 3];
        li = 0;
        for i in 0..9 {
            if edges[i] == -1 {
                bloc[li] = i;
                edges[i] = G2_EDGE_NORM_INV[2][li];
                li += 1;
            }
        }
        if is_parity(edges) {
            edges.swap(bloc[0], bloc[1]);
        }
    }

    pub fn g2_pack_triangles(&self) -> i32 {
        for i in 9..12 {
            assert_eq!(self.triangles_rlbd[i], TOD, "Tris must be in phase 1");
        }
        let mut used = [false; 9];
        let mut loc = [[0i32; 3]; 2];
        for xo in 0..2 {
            let mut found = 0;
            let mut passed = 0;
            for i in 0..9 {
                if self.triangles_rlbd[i] == xo as i32 {
                    loc[xo][found] = passed;
                    found += 1;
                    used[i] = true;
                    passed += 1;
                } else if !used[i] {
                    passed += 1;
                }
            }
            assert_eq!(found, 3, "Expected found=3");
        }
        pack_subset(&loc[1]) + pack_subset(&loc[0]) * n_cr(6, 3)
    }

    pub fn g2_set_triangles(&mut self, idx: i32) {
        assert!(
            (0..G2_TRIANGLES_SIZE).contains(&idx),
            "Index {idx} out of range"
        );
        let mut loc0 = [0i32; 3];
        let mut loc1 = [0i32; 3];
        unpack_subset(&mut loc0, idx / n_cr(6, 3));
        unpack_subset(&mut loc1, idx % n_cr(6, 3));
        let t = &mut self.triangles_rlbd;
        t[..9].fill(2);
        for v in loc0 {
            t[v as usize] = 0;
        }
        let mut nz = 0;
        let mut li = 0;
        for i in 0..9 {
            if t[i] == 0 {
                continue;
            }
            if li < 3 && nz == loc1[li] {
                t[i] = 1;
                li += 1;
            }
            nz += 1;
        }
        t[9..].fill(TOD);
    }

    /// g2PackTriples(color): 0 = U, 1 = F, 2 = BR, 3 = BL.
    pub fn g2_pack_triples(&self, color: i32) -> i32 {
        assert!((0..4).contains(&color), "color must be U, F, BR, or BL");
        G2_TRIPLE_CORNER_SIZE * self.g2_pack_triple_tris(color) + self.g2_pack_triple_corners(color)
    }

    pub fn g2_set_triples(&mut self, idx: i32, color: i32) {
        assert!(
            (0..G2_TRIPLE_SIZE).contains(&idx),
            "Index {idx} out of range"
        );
        self.g2_set_triple_tris(idx / G2_TRIPLE_CORNER_SIZE, color);
        self.g2_set_triple_corners(idx % G2_TRIPLE_CORNER_SIZE, color);
    }

    fn g2_pack_triple_corners(&self, color: i32) -> i32 {
        let mut idx = [0i32; 3];
        let mut orientation = 0;
        let mut found = 0;
        for i in 0..6 {
            let corner = self.corner_perm[i];
            let ori = self.corner_ori[i];
            if corner == -1 {
                continue;
            }
            let parity = CORNER_TRIPLE_COLOR_LOOKUP[color as usize][corner as usize];
            if parity != -1 {
                orientation |= (parity ^ ori) << found;
                idx[found] = i as i32;
                found += 1;
            }
        }
        assert_eq!(found, 3, "Expected 3 matching corners");
        pack_subset(&idx) * 8 + orientation
    }

    fn g2_pack_triple_tris(&self, color: i32) -> i32 {
        let mut idx = [0i32; 3];
        let mut found = 0;
        for i in 0..12 {
            if self.triangles_ufbrbl[i] == color {
                idx[found] = i as i32;
                found += 1;
            }
        }
        pack_subset(&idx)
    }

    fn g2_set_triple_tris(&mut self, idx: i32, color: i32) {
        assert!(
            (0..G2_TRIPLE_TRIANGLES_SIZE).contains(&idx),
            "Index {idx} out of range"
        );
        let mut loc = [0i32; 3];
        unpack_subset(&mut loc, idx);
        self.triangles_ufbrbl.fill(-1);
        for l in loc {
            self.triangles_ufbrbl[l as usize] = color;
        }
    }

    fn g2_set_triple_corners(&mut self, idx: i32, color: i32) {
        assert!(
            (0..G2_TRIPLE_CORNER_SIZE).contains(&idx),
            "Index {idx} out of range"
        );
        let lookup = &CORNER_TRIPLE_COLOR_LOOKUP[color as usize];
        let mut loc = [0i32; 3];
        unpack_subset(&mut loc, idx / 8);
        let orientation = idx % 8;
        let mut relevant = [0usize; 3];
        let mut found = 0;
        for i in 0..6 {
            if lookup[i] != -1 {
                relevant[found] = i;
                found += 1;
            }
        }
        self.corner_perm.fill(-1);
        self.corner_ori.fill(-1);
        for i in 0..3 {
            let perm = loc[i] as usize;
            let ori = (orientation >> i) & 1;
            self.corner_perm[perm] = relevant[i] as i32;
            self.corner_ori[perm] = ori ^ lookup[relevant[i]];
        }
    }

    pub fn g3_pack_corners(&self) -> i32 {
        self.pack_all_corner_permutation() * ALL_CORNER_ORIENTATION_SIZE
            + self.pack_all_corner_orientation()
    }

    pub fn g3_set_corners(&mut self, idx: i32) {
        assert!(
            (0..ALL_CORNER_ORIENTATION_SIZE * ALL_CORNER_PERMUTATION_SIZE).contains(&idx),
            "Index {idx} out of range"
        );
        self.set_all_corner_permutation(idx / ALL_CORNER_ORIENTATION_SIZE);
        self.set_all_corner_orientation(idx % ALL_CORNER_ORIENTATION_SIZE);
    }

    pub fn g3_pack_edges(&self) -> i32 {
        let mut loc = [-1i32; 4];
        for axis in 0..4 {
            for i in 0..3 {
                if G3_EDGES[axis][i] == self.edges[G3_EDGES[axis][0] as usize] {
                    loc[axis] = i as i32;
                }
            }
        }
        assert!(loc.iter().all(|&l| l != -1), "Could not find G3 edges");
        27 * loc[0] + 9 * loc[1] + 3 * loc[2] + loc[3]
    }

    pub fn g3_set_edges(&mut self, idx: i32) {
        assert!((0..G3_EDGE_SIZE).contains(&idx), "Index {idx} out of range");
        self.edges = std::array::from_fn(|i| i as i32);
        let mut remaining = idx;
        for axis in 0..4 {
            let coefficient = pow(3, 3 - axis as i32);
            let digit = remaining / coefficient;
            let a = &G3_EDGES[axis];
            for _ in 0..3 {
                if self.edges[a[0] as usize] == a[digit as usize] {
                    break;
                }
                for i in 0..2 {
                    self.edges.swap(a[0] as usize, a[i + 1] as usize);
                }
            }
            remaining -= coefficient * digit;
        }
    }

    pub fn corner_perm(&self) -> [i32; 6] {
        self.corner_perm
    }
    pub fn corner_ori(&self) -> [i32; 6] {
        self.corner_ori
    }
    pub fn edges(&self) -> [i32; 12] {
        self.edges
    }
    pub fn triangles_ufbrbl(&self) -> [i32; 12] {
        self.triangles_ufbrbl
    }
    pub fn triangles_rlbd(&self) -> [i32; 12] {
        self.triangles_rlbd
    }
}
