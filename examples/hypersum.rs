//! hyperaddition: put everything on a pile, then ask what it can become.
//!     cargo run --example hypersum

use pleccative::{all_bracketings, Arms, Pile};

fn main() {
    let xs = [Arms::<u32>::pos(5), Arms::neg(4), Arms::plec(10)];
    let pile = Pile::of(xs).expect("no overflow");
    println!(
        "totals: + {}, | {}, - {}",
        pile.total(pleccative::Sign::Pos),
        pile.total(pleccative::Sign::Plec),
        pile.total(pleccative::Sign::Neg)
    );
    println!("balance (the fair answer): {}", pile.balance());
    println!("radius (cancelled three ways): {}", pile.radius());

    // every bracketing lands in the ball; with three numbers on three rays,
    // exactly on its edge
    for v in all_bracketings(&xs) {
        println!(
            "a bracketing gives {v}, distance {} from the center",
            v.distance(pile.balance()).unwrap()
        );
    }

    // the whole hypersum along the | ray
    let reachable: Vec<String> = (0..=16)
        .map(Arms::plec)
        .filter(|&x| pile.contains(x))
        .map(|x| x.to_string())
        .collect();
    println!("on the | ray the pile can become: {}", reachable.join(" "));
}
