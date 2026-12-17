//! Port of cs/sq12phase/Square.java (phase-2 coordinates and tables).

/// 8! permutations per coordinate; the pruning table has 2x entries (ml).
pub const N_PERMS: usize = 40320;

/// Phase-2 coordinates extracted from a square-shaped FullCube.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Square {
    /// number encoding the edge permutation 0-40319
    pub edgeperm: i32,
    /// number encoding the corner permutation 0-40319
    pub cornperm: i32,
    /// true if top layer starts with edge left of seam
    pub top_edge_first: bool,
    /// true if bottom layer starts with edge right of seam
    pub bot_edge_first: bool,
    /// shape of middle layer
    pub ml: i32,
}

pub struct SquareTables {
    /// #twists to solve corner|edge permutation (Java byte[]).
    pub square_prun: Vec<i8>,
    /// Java char[] transition tables.
    pub twist_move: Vec<u16>,
    pub top_move: Vec<u16>,
    pub bottom_move: Vec<u16>,
}

const FACT: [i32; 8] = [1, 1, 2, 6, 24, 120, 720, 5040];

pub(crate) fn set8_perm(arr: &mut [i8; 8], mut idx: i32) {
    let mut val: i32 = 0x76543210;
    for i in 0..7 {
        let p = FACT[7 - i];
        let mut v = idx / p;
        idx -= v * p;
        v <<= 2;
        arr[i] = ((val >> v) & 0o7) as i8;
        let m = (1 << v) - 1;
        val = (val & m) + ((val >> 4) & !m);
    }
    arr[7] = val as i8;
}

pub(crate) fn get8_perm(arr: &[i8; 8]) -> u16 {
    let mut idx: i32 = 0;
    let mut val: i32 = 0x76543210;
    for i in 0..7 {
        let v = (arr[i] as i32) << 2;
        idx = (8 - i as i32) * idx + ((val >> v) & 0o7);
        val = val.wrapping_sub(0x11111110i32 << v);
    }
    idx as u16
}

/// Square.init().
pub(crate) fn build() -> SquareTables {
    let mut twist_move = vec![0u16; N_PERMS];
    let mut top_move = vec![0u16; N_PERMS];
    let mut bottom_move = vec![0u16; N_PERMS];
    let mut pos = [0i8; 8];

    for i in 0..N_PERMS {
        let ii = i as i32;
        //twist
        set8_perm(&mut pos, ii);
        pos.swap(2, 4);
        pos.swap(3, 5);
        twist_move[i] = get8_perm(&pos);

        //top layer turn
        set8_perm(&mut pos, ii);
        let temp = pos[0];
        pos[0] = pos[1];
        pos[1] = pos[2];
        pos[2] = pos[3];
        pos[3] = temp;
        top_move[i] = get8_perm(&pos);

        //bottom layer turn
        set8_perm(&mut pos, ii);
        let temp = pos[4];
        pos[4] = pos[5];
        pos[5] = pos[6];
        pos[6] = pos[7];
        pos[7] = temp;
        bottom_move[i] = get8_perm(&pos);
    }

    let mut prun = vec![-1i8; N_PERMS * 2];
    prun[0] = 0;
    let mut depth: i32 = 0;
    let mut done = 1;
    while done < N_PERMS * 2 {
        let inv = depth >= 11;
        let find = if inv { -1 } else { depth };
        let check = if inv { depth } else { -1 };
        depth += 1;
        'out: for i in 0..N_PERMS * 2 {
            if prun[i] as i32 != find {
                continue;
            }
            let mut perm = i >> 1;
            let ml = i & 1;

            //try twist
            let idx = (twist_move[perm] as usize) << 1 | (1 - ml);
            if prun[idx] as i32 == check {
                done += 1;
                prun[if inv { i } else { idx }] = depth as i8;
                if inv {
                    continue 'out;
                }
            }
            //try turning top layer
            for _ in 0..4 {
                perm = top_move[perm] as usize;
                let idx = perm << 1 | ml;
                if prun[idx] as i32 == check {
                    done += 1;
                    prun[if inv { i } else { idx }] = depth as i8;
                    if inv {
                        continue 'out;
                    }
                }
            }
            //try turning bottom layer
            for _ in 0..4 {
                perm = bottom_move[perm] as usize;
                let idx = perm << 1 | ml;
                if prun[idx] as i32 == check {
                    done += 1;
                    prun[if inv { i } else { idx }] = depth as i8;
                    if inv {
                        continue 'out;
                    }
                }
            }
        }
    }
    SquareTables {
        square_prun: prun,
        twist_move,
        top_move,
        bottom_move,
    }
}
