//! every 16-bit pair (4.3 billion) against the reference arithmetic. slow, so it's
//! ignored by default:  cargo test --release --test exhaustive -- --ignored

use pleccative::Plec16;

#[test]
#[ignore]
fn every_16_bit_pair() {
    let cap = Plec16::MAX_SIZE;
    for a in 0..=u16::MAX {
        let x = Plec16::from_bits(a);
        let xa = x.to_arms();
        for b in 0..=u16::MAX {
            let y = Plec16::from_bits(b);
            let (v, o) = x.overflowing_add(y);
            match xa.checked_comb(y.to_arms()).filter(|r| r.size() <= cap) {
                Some(r) => assert!(!o && v.to_arms() == r, "{x} + {y}"),
                None => assert!(o && v.size() == cap && v.sign() == x.sign(), "{x} + {y}"),
            }
        }
    }
}
