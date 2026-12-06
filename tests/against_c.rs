//! the thirds encoding against c-pleccatives' `plec.h`: 20 000 vectors that the c
//! library itself produced (tests/data/c_vectors.txt), at 8, 16, 32, 64 and 128 bits.

use pleccative::{Diff, Plec128, Plec16, Plec32, Plec64, Plec8};

fn hex(s: &str) -> u128 {
    u128::from_str_radix(s, 16).unwrap()
}

macro_rules! check {
    ($ty:ident, $raw:ty, $f:expr) => {{
        let f: &[&str] = $f;
        let x = $ty::from_bits(hex(f[1]) as $raw);
        let y = $ty::from_bits(hex(f[2]) as $raw);
        // add: value and overflow flag
        let (a, o) = x.overflowing_add(y);
        assert_eq!(a.to_bits() as u128, hex(f[4]), "{} add {x} {y}", f[0]);
        assert_eq!(o, f[5] == "1", "{} add flag {x} {y}", f[0]);
        // mul
        let (m, mo) = x.overflowing_mul(y);
        assert_eq!(m.to_bits() as u128, hex(f[7]), "{} mul {x} {y}", f[0]);
        assert_eq!(mo, f[8] == "1", "{} mul flag", f[0]);
        // divmod (flag 2 = divide by zero)
        match x.checked_div_rem(y) {
            Some((q, r)) => {
                assert_eq!(f[12], "0");
                assert_eq!(q.to_bits() as u128, hex(f[10]), "{} div q", f[0]);
                assert_eq!(r.to_bits() as u128, hex(f[11]), "{} div r", f[0]);
            }
            None => assert_eq!(f[12], "2"),
        }
        // sub: one or two answers
        let want_a = $ty::from_bits(hex(f[15]) as $raw).to_arms();
        let want_b = $ty::from_bits(hex(f[16]) as $raw).to_arms();
        match x.difference(y) {
            Some(Diff::One(d)) => assert!(f[14] == "1" && d == want_a, "{} sub {x} {y}", f[0]),
            Some(Diff::Two(d, e)) => assert!(
                f[14] == "2" && d == want_a && e == want_b,
                "{} sub {x} {y}",
                f[0]
            ),
            None => assert_eq!(f[17], "1", "{} sub overflow", f[0]),
        }
        assert_eq!(x.rot().to_bits() as u128, hex(f[19]), "{} rot", f[0]);
        assert_eq!(x.swap().to_bits() as u128, hex(f[21]), "{} swap", f[0]);
    }};
}

#[test]
fn matches_plec_h() {
    let data = include_str!("data/c_vectors.txt");
    let mut n = [0usize; 5];
    for line in data.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(f.len(), 22, "bad line: {line}");
        match f[0] {
            "8" => {
                check!(Plec8, u8, &f);
                n[0] += 1
            }
            "16" => {
                check!(Plec16, u16, &f);
                n[1] += 1
            }
            "32" => {
                check!(Plec32, u32, &f);
                n[2] += 1
            }
            "64" => {
                check!(Plec64, u64, &f);
                n[3] += 1
            }
            "128" => {
                check!(Plec128, u128, &f);
                n[4] += 1
            }
            w => panic!("unknown width {w}"),
        }
    }
    assert_eq!(n, [4000; 5]);
}
