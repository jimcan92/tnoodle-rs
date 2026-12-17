//! min2phase port: table fingerprints vs Java, coordinate round trips,
//! facelet conversion, verify error codes.
use tnoodle::min2phase::{cubie_cube::CubieCube, search, tables, tools, util, INVERSE_SOLUTION};

fn hash(values: impl IntoIterator<Item = i32>) -> u64 {
    values
        .into_iter()
        .flat_map(i32::to_be_bytes)
        .fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x100000001b3)
        })
}

#[test]
fn java_table_fingerprints() {
    // Oracle: harness/oracles/Min2phaseTableHashes.java (FNV-1a over Java
    // big-endian int values of every CoordCube table entry).
    let start = std::time::Instant::now();
    let t = tables();
    eprintln!(
        "min2phase table_init_ms={:.1}",
        start.elapsed().as_secs_f64() * 1000.0
    );
    let u16s = |v: &Vec<u16>| hash(v.iter().map(|&x| x as i32));
    let i32s = |v: &Vec<i32>| hash(v.iter().copied());
    assert_eq!(u16s(&t.slice_move), 0xe2625fdefb3961c9, "UDSliceMove");
    assert_eq!(u16s(&t.slice_conj), 0x61d609581cd36fbd, "UDSliceConj");
    assert_eq!(u16s(&t.twist_move), 0x52195f0bcd2d4b0d, "TwistMove");
    assert_eq!(u16s(&t.flip_move), 0x5f91cc7c9888e3b2, "FlipMove");
    assert_eq!(u16s(&t.cperm_move), 0x1b442ad512d6b2ae, "CPermMove");
    assert_eq!(u16s(&t.eperm_move), 0xaadafc2ad2ff43cf, "EPermMove");
    assert_eq!(u16s(&t.mperm_move), 0xda22a0fa9619a865, "MPermMove");
    assert_eq!(u16s(&t.mperm_conj), 0x6603c658f95cd5a5, "MPermConj");
    assert_eq!(u16s(&t.comb_move), 0xf43694eea36aaf25, "CCombPMove");
    assert_eq!(u16s(&t.comb_conj), 0xff72c6238467f525, "CCombPConj");
    assert_eq!(
        i32s(&t.slice_twist_prun),
        0x48cfb49141a79852,
        "UDSliceTwistPrun"
    );
    assert_eq!(
        i32s(&t.slice_flip_prun),
        0xbe3240d877f9a04e,
        "UDSliceFlipPrun"
    );
    assert_eq!(
        i32s(&t.twist_flip_prun),
        0xde72906a1c75e9e4,
        "TwistFlipPrun"
    );
    assert_eq!(i32s(&t.mcperm_prun), 0xbbd52e409baab581, "MCPermPrun");
    assert_eq!(
        i32s(&t.eperm_comb_prun),
        0x6454e8d935e0dad0,
        "EPermCCombPPrun"
    );
}

#[test]
fn coordinate_roundtrips() {
    for idx in 0..40320 {
        let mut c = CubieCube::default();
        c.set_cperm(idx);
        assert_eq!(c.get_cperm(), idx);
        c.set_eperm(idx);
        assert_eq!(c.get_eperm(), idx);
    }
    for idx in 0..2187 {
        let mut c = CubieCube::default();
        c.set_twist(idx);
        assert_eq!(c.get_twist(), idx);
    }
    for idx in 0..2048 {
        let mut c = CubieCube::default();
        c.set_flip(idx);
        assert_eq!(c.get_flip(), idx);
    }
    for idx in 0..495 {
        let mut c = CubieCube::default();
        c.set_ud_slice(idx);
        assert_eq!(c.get_ud_slice(), idx);
    }
}

#[test]
fn facelets_and_verify() {
    let solved = util::to_face_cube(&CubieCube::default());
    assert_eq!(
        solved,
        "UUUUUUUUURRRRRRRRRFFFFFFFFFDDDDDDDDDLLLLLLLLLBBBBBBBBB"
    );
    assert_eq!(tools::verify(&solved), 0);
    // Superflip as given in Search.java's documentation.
    assert_eq!(
        util::to_face_cube(&CubieCube::new(0, 0, 0, 2047)),
        "UBULURUFURURFRBRDRFUFLFRFDFDFDLDRDBDLULBLFLDLBUBRBLBDB"
    );
    assert_eq!(
        tools::from_scramble("F U' F2 D' B U R' F' L D' R' U' L U B' D2 R' F U2 D2").unwrap(),
        "FBLLURRFBUUFBRFDDFUULLFRDDLRFBLDRFBLUUBFLBDDBUURRBLDDR"
    );
    assert_eq!(tools::verify("short"), -1);
    let mut twisted = solved.into_bytes();
    twisted.swap(8, 9); // U9 <-> R1: corner twisted / colors broken
    assert!(tools::verify(std::str::from_utf8(&twisted).unwrap()) < 0);
}

/// Exact outputs of the patched (virtual-clock) Java SearchWCA for fixed states.
#[test]
fn search_matches_java_virtual_clock() {
    let cases: [(&str, [&str; 4]); 2] = [
        (
            "R U2 F' L D B2 R' U F2 D' L2 B U' R2 F D2 L' B' U R F'",
            [
                "R' U L F' L B U R F2 U2 D2 B2 L U2 R B2 L2 F2 R B' R",
                "R2 B' D2 B U2 R2 B L2 R2 D L2 F' L B L' D F' L2 R'",
                "U F U' B2 D R' D2 R F2 D2 F' L2 U2 B' U2 D2 L2 B R D'",
                "R L2 F D' L B' L' F L2 D' R2 L2 B' R2 U2 B' D2 B R2",
            ],
        ),
        (
            "D2 B L' U2 R F' D L B2 U' F R2 D' L2 U B' R' F2 U2 L D'",
            [
                "D R2 U' R B2 D2 F' U B U2 B2 R U2 L2 F2 U2 D2 R' F2 B2",
                "B2 U2 F2 R' B2 F2 D2 R2 F2 R B U' F D2 B2 R' U R2 D'",
                "U' B2 L2 R2 U B2 D2 L2 B' L' F2 D2 U R' B' F2 L' B' F",
                "F' B L F2 B R U' D2 F2 L B L2 D2 B2 U' R2 L2 B2 U",
            ],
        ),
    ];
    for (scramble, expected) in cases {
        let f = tools::from_scramble(scramble).unwrap();
        let got = [
            search::solution_wca(&f, 21, 60000, 0, 0, None, None, true).unwrap(),
            search::solution_wca(&f, 21, 60000, 200, INVERSE_SOLUTION, None, None, true).unwrap(),
            search::solution_wca(
                &f,
                21,
                60000,
                200,
                INVERSE_SOLUTION,
                Some("R"),
                Some("F"),
                true,
            )
            .unwrap(),
            search::solution_wca(&f, 20, 60000, 100, 0, Some("U"), None, true).unwrap(),
        ];
        for (g, e) in got.iter().zip(expected) {
            assert_eq!(g.trim(), e, "{scramble}");
        }
        // The inverse solution regenerates the state.
        assert_eq!(tools::from_scramble(got[1].trim()).unwrap(), f);
    }
    // Search.java's documented 20-move example needs more than 60000 probes
    // for a <= 21 move solution: Java also answers "Error 8" here.
    let hard =
        tools::from_scramble("F U' F2 D' B U R' F' L D' R' U' L U B' D2 R' F U2 D2").unwrap();
    assert_eq!(
        search::solution_wca(&hard, 21, 60000, 0, 0, None, None, true).unwrap(),
        "Error 8"
    );
    assert_eq!(
        search::solution_wca(&hard, 21, 60000, 0, 0, Some("X"), None, true).unwrap(),
        "Error 9"
    );
}
