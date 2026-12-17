use serde::Deserialize;
use tnoodle::rng::{JavaRandom, JdkRandom, Sha1Prng};

#[derive(Deserialize)]
struct Fixtures {
    sha1prng: Vec<ShaFixture>,
    java_random: Vec<JdkFixture>,
}
#[derive(Deserialize)]
struct ShaFixture {
    seed: String,
    bytes100: Vec<u8>,
    mixed: Vec<Op>,
}
#[derive(Deserialize)]
struct JdkFixture {
    seed: String,
    mixed: Vec<Op>,
}
#[derive(Deserialize)]
#[serde(tag = "op")]
enum Op {
    #[serde(rename = "nextInt")]
    Int { v: i32 },
    #[serde(rename = "nextIntBound")]
    Bound { bound: i32, v: i32 },
    #[serde(rename = "nextLong")]
    Long { v: String },
    #[serde(rename = "nextBoolean")]
    Boolean { v: bool },
    #[serde(rename = "nextDoubleBits")]
    Double { v: String },
}
fn check(r: &mut dyn JavaRandom, ops: Vec<Op>) {
    for (i, op) in ops.into_iter().enumerate() {
        match op {
            Op::Int { v } => assert_eq!(r.next_int(), v, "op {i}"),
            Op::Bound { bound, v } => assert_eq!(r.next_int_bound(bound), v, "op {i}"),
            Op::Long { v } => assert_eq!(r.next_long(), v.parse::<i64>().unwrap(), "op {i}"),
            Op::Boolean { v } => assert_eq!(r.next_boolean(), v, "op {i}"),
            Op::Double { v } => assert_eq!(
                r.next_double().to_bits() as i64,
                v.parse::<i64>().unwrap(),
                "op {i}"
            ),
        }
    }
}
fn fixtures() -> Fixtures {
    serde_json::from_str(include_str!("../../../fixtures/rng.json")).unwrap()
}
#[test]
fn sha1prng_all_fixtures() {
    for f in fixtures().sha1prng {
        let mut r = Sha1Prng::seeded(f.seed.as_bytes());
        let mut bytes = [0; 100];
        r.next_bytes(&mut bytes);
        assert_eq!(bytes.as_slice(), f.bytes100, "seed {:?}", f.seed);
        check(&mut r, f.mixed);
    }
}
#[test]
fn jdk_all_fixtures() {
    for f in fixtures().java_random {
        check(&mut JdkRandom::new(f.seed.parse().unwrap()), f.mixed);
    }
}
#[test]
fn sha_byte_chunking_and_empty_calls() {
    for size in 1..45 {
        let mut a = Sha1Prng::seeded("é🦀".as_bytes());
        let mut b = a.clone();
        let mut expected = [0; 211];
        a.next_bytes(&mut expected);
        let mut actual = [0; 211];
        for chunk in actual.chunks_mut(size) {
            b.next_bytes(&mut []);
            b.next_bytes(chunk);
        }
        assert_eq!(actual, expected);
        assert_eq!(a.next_long(), b.next_long());
    }
}
struct Script {
    values: std::vec::IntoIter<i32>,
    bits: Vec<u32>,
}
impl JavaRandom for Script {
    fn next(&mut self, bits: u32) -> i32 {
        self.bits.push(bits);
        self.values.next().unwrap()
    }
}
#[test]
fn rejection_signed_long_float_and_byte_order() {
    let mut r = Script {
        values: vec![i32::MAX, 5].into_iter(),
        bits: vec![],
    };
    assert_eq!(r.next_int_bound(1_073_741_825), 5);
    assert_eq!(r.bits, vec![31, 31]);
    let mut r = Script {
        values: vec![1, -1, 0x12345678, 0xabcdef01u32 as i32, 0xffffff].into_iter(),
        bits: vec![],
    };
    assert_eq!(r.next_long(), (1i64 << 32) - 1);
    let mut bytes = [0; 5];
    r.next_bytes(&mut bytes);
    assert_eq!(bytes, [0x78, 0x56, 0x34, 0x12, 1]);
    assert_eq!(r.next_float().to_bits(), 0x3f7fffff);
}
#[test]
#[should_panic(expected = "bound must be positive")]
fn invalid_bound() {
    JdkRandom::new(0).next_int_bound(0);
}
#[test]
fn reseeding_discards_remainder() {
    let mut a = Sha1Prng::seeded(b"x");
    let mut b = a.clone();
    a.next_bytes(&mut [0; 1]);
    b.next_bytes(&mut [0; 20]);
    a.set_seed(b"y");
    b.set_seed(b"y");
    assert_eq!(a.next_long(), b.next_long());
    assert_ne!(a.next_long(), Sha1Prng::seeded(b"y").next_long());
}
