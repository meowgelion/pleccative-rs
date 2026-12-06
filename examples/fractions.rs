//! reciprocals, fractions, powers and roots, with exact fraction sizes.
//!
//!     cargo run --example fractions

use pleccative::{Arms, Frac};

fn main() {
    let f = |n: u64, d: u64| Frac::new(n, d).unwrap();
    let (p, q, n) = (Arms::<Frac>::pos, Arms::<Frac>::plec, Arms::<Frac>::neg);

    println!("reciprocals: | and − swap");
    for x in [p(f(2, 1)), q(f(2, 1)), n(f(2, 1))] {
        println!("  1/{x} = {}", x.recip().unwrap());
    }

    println!("\ndivision: same signs give +");
    println!("  |6 / |2 = {}", q(f(6, 1)) / q(f(2, 1)));
    println!("  |3 / −2 = {}", q(f(3, 1)) / n(f(2, 1)));

    println!("\nfractions add by cross-multiplying: a/b ⊙ c/d = (ad ⊙ bc)/(bd)");
    let (a, b, c, d) = (q(f(1, 1)), p(f(2, 1)), n(f(1, 1)), p(f(3, 1)));
    println!("  {a}/{b} ⊙ {c}/{d} = {}", a / b + c / d);
    println!(
        "  ({a}·{d} ⊙ {b}·{c})/({b}·{d}) = {}",
        (a * d + b * c) / (b * d)
    );

    println!("\npowers: the sign goes round every three steps");
    for k in -2..=4 {
        println!("  (|2)^{k} = {}", q(f(2, 1)).checked_powi(k).unwrap());
    }

    println!("\nroots: one if 3 ∤ n, three or none if 3 | n");
    let show = |x: Arms<Frac>, k: u32| {
        let r: Vec<String> = x.roots(k).iter().map(|r| r.to_string()).collect();
        let r = if r.is_empty() {
            "none".to_string()
        } else {
            r.join(", ")
        };
        let name = match k {
            2 => "square".to_string(),
            3 => "cube".to_string(),
            _ => format!("{k}th"),
        };
        println!("  {name} roots of {x}: {r}");
    };
    show(n(f(4, 1)), 2);
    show(q(f(4, 1)), 2);
    show(p(f(8, 1)), 3);
    show(q(f(8, 1)), 3);
    show(q(f(32, 243)), 5);

    println!("\nfractional powers: fine when 3 ∤ the denominator");
    for (a, b) in [(1, 2), (3, 2), (-1, 2), (1, 3)] {
        let r = q(f(64, 1)).checked_pow_ratio(a, b);
        let r = r.map_or("none".to_string(), |r| r.to_string());
        println!("  (|64)^({a}/{b}) = {r}");
    }
}
