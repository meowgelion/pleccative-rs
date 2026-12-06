//! hyperfields, K, tropical pleccatives and polynomial roots.
//!     cargo run --example algebra

use pleccative::f4::F4;
use pleccative::hyperfield::{check_axioms, turn_never_cancels, V};
use pleccative::k::{self, KPoly};
use pleccative::{tropical, Arms};

fn main() {
    // the axiom list, checked exhaustively
    println!("F4 is a pleccative hyperfield: {:?}", check_axioms::<F4>());
    println!("V  is a pleccative hyperfield: {:?}", check_axioms::<V>());
    println!(
        "the turn never cancels 1 in V: {}",
        turn_never_cancels::<V>()
    );

    // K: sums are sets, and associative
    let (p, q) = (Arms::<f64>::pos, Arms::<f64>::plec);
    println!("in K, +2 ⊞ |2 = {:?}", k::add(p(2.0), q(2.0)));
    println!("in K, +2 ⊞ +2 = {:?}", k::add(p(2.0), p(2.0)));

    // tropical pleccatives keep both cancellers
    let s = tropical::add(p(1.0), q(1.0));
    println!("tropical +1 ⊞ |1 contains 0: {}", s.contains(Arms::zero()));

    // roots of x^3 + 1 over K: the three size-1 numbers
    let poly = KPoly::new(vec![p(1.0), Arms::zero(), Arms::zero(), p(1.0)]);
    for (root, mult) in poly.roots() {
        println!("x^3 + 1 has root {root} with multiplicity {mult}");
    }
    // a polynomial with roots at two sizes: 4 + 2x + x^2 has its sign roots at size 2
    let poly = KPoly::new(vec![p(4.0), p(2.0), p(1.0)]);
    for (root, mult) in poly.roots() {
        println!("4 + 2x + x^2 has root {root} with multiplicity {mult}");
    }
}
