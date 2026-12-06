//! the rules, brackets, subtraction and products.   cargo run --example basics

use pleccative::{Arms, Diff};

fn main() {
    let (p, q, n) = (Arms::<u32>::pos, Arms::<u32>::plec, Arms::<u32>::neg);

    println!("|1 + |2 = {}", q(1) + q(2));
    println!("|5 + 4  = {}", q(5) + p(4));
    println!("|4 + -4 = {}", q(4) + n(4));

    // brackets matter once all three rays show up
    let (x, y, z) = (q(5), p(4), n(4));
    println!("({x} + {y}) + {z} = {}", (x + y) + z);
    println!("{x} + ({y} + {z}) = {}", x + (y + z));
    println!("associates? {}", Arms::associates(x, y, z));

    // +1 has two opposites
    let (a, b) = p(1).cancellers().unwrap();
    println!("+1 is cancelled by {a} and by {b}");

    // subtraction is a set
    match q(1).difference(q(2)).unwrap() {
        Diff::One(d) => println!("|1 - |2 = {d}"),
        Diff::Two(d, e) => println!("|1 - |2 = {d} or {e}"),
    }

    // the cyclic product: |·| = −
    println!("|2 * |3 = {}", q(2) * q(3));

    // parse from text
    let v: Arms<u64> = "|7".parse().expect("a number");
    println!("parsed {v}, sign {}, size {}", v.sign(), v.size());
}
