//! Port of cs/threephase/Util.java and Moves.java (the parts the solver uses).

/// Util.Cnk (binomial coefficients, 25x25; entries with j > i are 0).
pub(crate) const CNK: [[i32; 25]; 25] = {
    let mut c = [[0i32; 25]; 25];
    let mut i = 0;
    while i < 25 {
        c[i][i] = 1;
        c[i][0] = 1;
        i += 1;
    }
    let mut i = 1;
    while i < 25 {
        let mut j = 1;
        while j <= i {
            c[i][j] = c[i - 1][j] + c[i - 1][j - 1];
            j += 1;
        }
        i += 1;
    }
    c
};

/// Util.fact (0! .. 12!).
pub(crate) const FACT: [i32; 13] = {
    let mut f = [0i32; 13];
    f[0] = 1;
    let mut i = 0;
    while i < 12 {
        f[i + 1] = f[i] * (i as i32 + 1);
        i += 1;
    }
    f
};

/// Util.swap(arr, a, b, c, d, key): key 0 = 4-cycle forward, 1 = two
/// 2-cycles, 2 = 4-cycle backward.
#[inline]
pub(crate) fn swap4<T: Copy>(arr: &mut [T], a: usize, b: usize, c: usize, d: usize, key: i32) {
    match key {
        0 => {
            let temp = arr[d];
            arr[d] = arr[c];
            arr[c] = arr[b];
            arr[b] = arr[a];
            arr[a] = temp;
        }
        1 => {
            arr.swap(a, c);
            arr.swap(b, d);
        }
        2 => {
            let temp = arr[a];
            arr[a] = arr[b];
            arr[b] = arr[c];
            arr[c] = arr[d];
            arr[d] = temp;
        }
        _ => {}
    }
}

/// Util.set8Perm.
pub(crate) fn set8_perm(arr: &mut [i8; 8], mut idx: i32) {
    let mut val: i32 = 0x76543210;
    for i in 0..7 {
        let p = FACT[7 - i];
        let mut v = idx / p;
        idx -= v * p;
        v <<= 2;
        arr[i] = ((val >> v) & 0xf) as i8;
        let m = (1i32 << v) - 1;
        val = (val & m) + ((val >> 4) & !m);
    }
    arr[7] = val as i8;
}

/// Util.parity.
pub(crate) fn parity(arr: &[i8]) -> i32 {
    let mut parity = 0;
    let len = arr.len();
    for i in 0..len {
        for j in i..len {
            if arr[i] > arr[j] {
                parity ^= 1;
            }
        }
    }
    parity
}

/// Util.tomove: parse a move string into threephase move indices.
pub(crate) fn tomove(s: &str) -> Vec<i32> {
    let mut arr = Vec::new();
    let mut axis: i32 = -1;
    for ch in s.chars() {
        match ch {
            'U' => axis = 0,
            'R' => axis = 3,
            'F' => axis = 6,
            'D' => axis = 9,
            'L' => axis = 12,
            'B' => axis = 15,
            'u' => axis = 18,
            'r' => axis = 21,
            'f' => axis = 24,
            'd' => axis = 27,
            'l' => axis = 30,
            'b' => axis = 33,
            ' ' => {
                if axis != -1 {
                    arr.push(axis);
                }
                axis = -1;
            }
            '2' => axis += 1,
            '\'' => axis += 2,
            'w' => axis += 18,
            _ => continue,
        }
    }
    if axis != -1 {
        arr.push(axis);
    }
    arr
}

// Moves.java
pub(crate) const UX1: i32 = 0;
pub(crate) const UX2: i32 = 1;
pub(crate) const UX3: i32 = 2;
pub(crate) const RX1: i32 = 3;
pub(crate) const RX2: i32 = 4;
pub(crate) const RX3: i32 = 5;
pub(crate) const FX1: i32 = 6;
pub(crate) const FX2: i32 = 7;
pub(crate) const FX3: i32 = 8;
pub(crate) const DX1: i32 = 9;
pub(crate) const DX2: i32 = 10;
pub(crate) const DX3: i32 = 11;
pub(crate) const LX1: i32 = 12;
pub(crate) const LX2: i32 = 13;
pub(crate) const LX3: i32 = 14;
pub(crate) const BX1: i32 = 15;
pub(crate) const BX2: i32 = 16;
pub(crate) const BX3: i32 = 17;
pub(crate) const UW1: i32 = 18;
pub(crate) const UW2: i32 = 19;
pub(crate) const RW1: i32 = 21;
pub(crate) const RW2: i32 = 22;
pub(crate) const RW3: i32 = 23;
pub(crate) const FW1: i32 = 24;
pub(crate) const FW2: i32 = 25;
pub(crate) const DW1: i32 = 27;
pub(crate) const DW2: i32 = 28;
pub(crate) const DW3: i32 = 29;
pub(crate) const LW1: i32 = 30;
pub(crate) const LW2: i32 = 31;
pub(crate) const LW3: i32 = 32;
pub(crate) const BW2: i32 = 34;
pub(crate) const BW3: i32 = 35;
pub(crate) const EOM: i32 = 36;

pub(crate) const MOVE2STR: [&str; 36] = [
    "U  ", "U2 ", "U' ", "R  ", "R2 ", "R' ", "F  ", "F2 ", "F' ", "D  ", "D2 ", "D' ", "L  ",
    "L2 ", "L' ", "B  ", "B2 ", "B' ", "Uw ", "Uw2", "Uw'", "Rw ", "Rw2", "Rw'", "Fw ", "Fw2",
    "Fw'", "Dw ", "Dw2", "Dw'", "Lw ", "Lw2", "Lw'", "Bw ", "Bw2", "Bw'",
];

pub(crate) const MOVE2STD: [i32; 29] = [
    UX1, UX2, UX3, RX1, RX2, RX3, FX1, FX2, FX3, DX1, DX2, DX3, LX1, LX2, LX3, BX1, BX2, BX3, UW2,
    RW1, RW2, RW3, FW2, DW2, LW1, LW2, LW3, BW2, EOM,
];

pub(crate) const MOVE3STD: [i32; 21] = [
    UX1, UX2, UX3, RX2, FX1, FX2, FX3, DX1, DX2, DX3, LX2, BX1, BX2, BX3, UW2, RW2, FW2, DW2, LW2,
    BW2, EOM,
];

/// Moves' static move-restriction tables.
pub(crate) struct MoveTables {
    pub ckmv2: [[bool; 28]; 29],
    pub ckmv3: [[bool; 20]; 21],
    pub skip_axis2: [i32; 28],
    pub skip_axis3: [i32; 20],
}

pub(crate) fn move_tables() -> MoveTables {
    let mut ckmv = [[false; 36]; 37];
    for i in 0..36 {
        for j in 0..36 {
            ckmv[i][j] = (i / 3 == j / 3) || ((i / 3 % 3 == j / 3 % 3) && (i > j));
        }
        ckmv[36][i] = false;
    }
    let mut ckmv2 = [[false; 28]; 29];
    for i in 0..29 {
        for j in 0..28 {
            ckmv2[i][j] = ckmv[MOVE2STD[i] as usize][MOVE2STD[j] as usize];
        }
    }
    let mut ckmv3 = [[false; 20]; 21];
    for i in 0..21 {
        for j in 0..20 {
            ckmv3[i][j] = ckmv[MOVE3STD[i] as usize][MOVE3STD[j] as usize];
        }
    }
    let mut skip_axis2 = [0i32; 28];
    for i in 0..28 {
        skip_axis2[i] = 28;
        for j in i..28 {
            if !ckmv2[i][j] {
                skip_axis2[i] = j as i32 - 1;
                break;
            }
        }
    }
    let mut skip_axis3 = [0i32; 20];
    for i in 0..20 {
        skip_axis3[i] = 20;
        for j in i..20 {
            if !ckmv3[i][j] {
                skip_axis3[i] = j as i32 - 1;
                break;
            }
        }
    }
    MoveTables {
        ckmv2,
        ckmv3,
        skip_axis2,
        skip_axis3,
    }
}
