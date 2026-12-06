//! the thirds encoding: every bit pattern is a number, and nothing overflows silently.
//!     cargo run --release --example bits

use pleccative::{Plec64, Plec8, Sign};
use std::time::Instant;

fn main() {
    let x = Plec8::new(Sign::Plec, 5).unwrap();
    let y = Plec8::new(Sign::Pos, 4).unwrap();
    println!(
        "{x} is the byte {:#04x}, {y} is {:#04x}",
        x.to_bits(),
        y.to_bits()
    );
    println!("{x} + {y} = {}", x + y);

    let big = Plec8::new(Sign::Neg, Plec8::MAX_SIZE).unwrap();
    let (v, overflowed) = big.overflowing_add(big);
    println!("{big} + {big} = {v} (overflowed: {overflowed})");
    println!("checked: {:?}", big.checked_add(big));

    // speed, roughly: sum the same 10 million numbers as thirds codes and as plain
    // u64s (the inputs are built first, so only the additions are timed)
    let n = 10_000_000u64;
    let signs = [Sign::Pos, Sign::Plec, Sign::Neg];
    let codes: Vec<Plec64> = (0..n)
        .map(|i| Plec64::new(signs[(i * 7 % 3) as usize], i % 1000 + 1).unwrap())
        .collect();
    let plain: Vec<u64> = (0..n).map(|i| i % 1000 + 1).collect();
    for round in 0..3 {
        let t = Instant::now();
        let acc = codes.iter().fold(Plec64::ZERO, |a, &x| a + x);
        let tp = t.elapsed();
        let t = Instant::now();
        let sum = plain.iter().fold(0u64, |a, &x| a.wrapping_add(x));
        let tu = t.elapsed();
        println!("round {round}: thirds {tp:?} ({acc}), plain u64 {tu:?} ({sum})");
    }
    println!("(a fold is one long chain: ordinary sums can be reordered and vectorized,");
    println!(" pleccative ones can't, because the order matters)");

    // element-wise: many independent additions, which the compiler can vectorize
    let other: Vec<Plec64> = codes.iter().rev().copied().collect();
    let other_plain: Vec<u64> = plain.iter().rev().copied().collect();
    for round in 0..3 {
        let t = Instant::now();
        let out: Vec<Plec64> = codes.iter().zip(&other).map(|(&a, &b)| a + b).collect();
        let tp = t.elapsed();
        let t = Instant::now();
        let out_plain: Vec<u64> = plain
            .iter()
            .zip(&other_plain)
            .map(|(&a, &b)| a.wrapping_add(b))
            .collect();
        let tu = t.elapsed();
        println!(
            "element-wise round {round}: thirds {tp:?}, plain u64 {tu:?} ({} {})",
            out[0], out_plain[0]
        );
    }
}
