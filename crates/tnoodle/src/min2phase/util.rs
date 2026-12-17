//! Port of cs/min2phase/Util.java (move/facelet constants, coordinate helpers).
//! Java `byte` cubie arrays are `u8` here: every value min2phase stores is
//! non-negative and below 128, so signed/unsigned semantics coincide.
use super::cubie_cube::CubieCube;

/// Facelet colors U, R, F, D, L, B as indices.
pub const U: u8 = 0;
pub const D: u8 = 3;

pub const CORNER_FACELET: [[u8; 3]; 8] = [
    [8, 9, 20],
    [6, 18, 38],
    [0, 36, 47],
    [2, 45, 11],
    [29, 26, 15],
    [27, 44, 24],
    [33, 53, 42],
    [35, 17, 51],
];
pub const EDGE_FACELET: [[u8; 2]; 12] = [
    [5, 10],
    [7, 19],
    [3, 37],
    [1, 46],
    [32, 16],
    [28, 25],
    [30, 43],
    [34, 52],
    [23, 12],
    [21, 41],
    [50, 39],
    [48, 14],
];

/// Binomial coefficients Cnk[n][k], 0 <= n, k < 13.
pub const CNK: [[i32; 13]; 13] = {
    let mut c = [[0i32; 13]; 13];
    let mut i = 0;
    while i < 13 {
        c[i][0] = 1;
        c[i][i] = 1;
        let mut j = 1;
        while j < i {
            c[i][j] = c[i - 1][j - 1] + c[i - 1][j];
            j += 1;
        }
        i += 1;
    }
    c
};

pub const UD2STD: [i32; 18] = [0, 1, 2, 4, 7, 9, 10, 11, 13, 16, 3, 5, 6, 8, 12, 14, 15, 17];
pub const STD2UD: [i32; 18] = {
    let mut s = [0i32; 18];
    let mut i = 0;
    while i < 18 {
        s[UD2STD[i] as usize] = i as i32;
        i += 1;
    }
    s
};
pub const CKMV2BIT: [i32; 11] = {
    let mut ck = [0i32; 11];
    let mut i = 0;
    while i < 10 {
        let ix = UD2STD[i] / 3;
        let mut j = 0;
        while j < 10 {
            let jx = UD2STD[j] / 3;
            let bit = if ix == jx || (ix % 3 == jx % 3 && ix >= jx) {
                1
            } else {
                0
            };
            ck[i] |= bit << j;
            j += 1;
        }
        i += 1;
    }
    ck
};

/// Java `int >> n` (shift distance taken mod 32).
#[inline(always)]
pub fn jshr(x: i32, n: i32) -> i32 {
    x >> (n & 31)
}
/// Java `int << n` (shift distance taken mod 32, wrapping).
#[inline(always)]
pub fn jshl(x: i32, n: i32) -> i32 {
    x.wrapping_shl((n & 31) as u32)
}

/// Util.toCubieCube: facelet colors (0..6) to cubies.
pub fn to_cubie_cube(f: &[u8; 54], cc: &mut CubieCube) {
    cc.ca = [0; 8];
    cc.ea = [0; 12];
    for i in 0..8 {
        let mut ori = 0;
        while ori < 3 {
            let c = f[CORNER_FACELET[i][ori] as usize];
            if c == U || c == D {
                break;
            }
            ori += 1;
        }
        let col1 = f[CORNER_FACELET[i][(ori + 1) % 3] as usize];
        let col2 = f[CORNER_FACELET[i][(ori + 2) % 3] as usize];
        for j in 0..8 {
            if col1 == CORNER_FACELET[j][1] / 9 && col2 == CORNER_FACELET[j][2] / 9 {
                cc.ca[i] = ((ori % 3) << 3 | j) as u8;
                break;
            }
        }
    }
    for i in 0..12 {
        for j in 0..12 {
            let a = f[EDGE_FACELET[i][0] as usize];
            let b = f[EDGE_FACELET[i][1] as usize];
            if a == EDGE_FACELET[j][0] / 9 && b == EDGE_FACELET[j][1] / 9 {
                cc.ea[i] = (j << 1) as u8;
                break;
            }
            if a == EDGE_FACELET[j][1] / 9 && b == EDGE_FACELET[j][0] / 9 {
                cc.ea[i] = (j << 1 | 1) as u8;
                break;
            }
        }
    }
}

/// Util.toFaceCube: 54-character URFDLB facelet string.
pub fn to_face_cube(cc: &CubieCube) -> String {
    const TS: [u8; 6] = *b"URFDLB";
    let mut f = [0u8; 54];
    for (i, v) in f.iter_mut().enumerate() {
        *v = TS[i / 9];
    }
    for c in 0..8 {
        let j = (cc.ca[c] & 7) as usize;
        let ori = (cc.ca[c] >> 3) as usize;
        for n in 0..3 {
            f[CORNER_FACELET[c][(n + ori) % 3] as usize] = TS[(CORNER_FACELET[j][n] / 9) as usize];
        }
    }
    for e in 0..12 {
        let j = (cc.ea[e] >> 1) as usize;
        let ori = (cc.ea[e] & 1) as usize;
        for n in 0..2 {
            f[EDGE_FACELET[e][(n + ori) % 2] as usize] = TS[(EDGE_FACELET[j][n] / 9) as usize];
        }
    }
    f.iter().map(|&b| b as char).collect()
}

pub fn get_n_parity(mut idx: i32, n: i32) -> i32 {
    let mut p = 0;
    let mut i = n - 2;
    while i >= 0 {
        p ^= idx % (n - i);
        idx /= n - i;
        i -= 1;
    }
    p & 1
}

#[inline(always)]
fn set_val(val0: u8, val: i32, is_edge: bool) -> u8 {
    let v0 = val0 as i32;
    (if is_edge {
        val << 1 | v0 & 1
    } else {
        val | v0 & 0xf8
    }) as u8
}

#[inline(always)]
fn get_val(val0: u8, is_edge: bool) -> i32 {
    if is_edge {
        (val0 >> 1) as i32
    } else {
        (val0 & 7) as i32
    }
}

pub fn set_n_perm(arr: &mut [u8], mut idx: i32, n: usize, is_edge: bool) {
    let mut val: i64 = 0xFEDCBA9876543210u64 as i64;
    let mut extract: i64 = 0;
    for p in 2..=n as i32 {
        extract = extract << 4 | (idx % p) as i64;
        idx /= p;
    }
    for item in arr.iter_mut().take(n - 1) {
        let v = ((extract as i32) & 0xf) << 2;
        extract >>= 4;
        *item = set_val(*item, (val >> v & 0xf) as i32, is_edge);
        let m = (1i64 << v).wrapping_sub(1);
        val = val & m | val >> 4 & !m;
    }
    arr[n - 1] = set_val(arr[n - 1], (val & 0xf) as i32, is_edge);
}

pub fn get_n_perm(arr: &[u8], n: usize, is_edge: bool) -> i32 {
    let mut idx: i32 = 0;
    let mut val: i64 = 0xFEDCBA9876543210u64 as i64;
    for (i, &a) in arr.iter().enumerate().take(n - 1) {
        let v = get_val(a, is_edge) << 2;
        idx = (n - i) as i32 * idx + (val >> v & 0xf) as i32;
        val = val.wrapping_sub(0x1111111111111110i64.wrapping_shl(v as u32));
    }
    idx
}

pub fn get_comb(arr: &[u8], mask: i32, is_edge: bool) -> i32 {
    let mut idx_c = 0;
    let mut r = 4usize;
    for i in (0..arr.len()).rev() {
        let perm = get_val(arr[i], is_edge);
        if (perm & 0xc) == mask {
            idx_c += CNK[i][r];
            r = r.wrapping_sub(1);
        }
    }
    idx_c
}

pub fn set_comb(arr: &mut [u8], mut idx_c: i32, mask: i32, is_edge: bool) {
    let end = arr.len() as i32 - 1;
    let mut r: i32 = 4;
    let mut fill = end;
    for i in (0..arr.len()).rev() {
        if idx_c >= CNK[i][r as usize] {
            idx_c -= CNK[i][r as usize];
            r -= 1;
            arr[i] = set_val(arr[i], r | mask, is_edge);
        } else {
            if (fill & 0xc) == mask {
                fill -= 4;
            }
            arr[i] = set_val(arr[i], fill, is_edge);
            fill -= 1;
        }
    }
}
