//! reciprocals, division, powers and roots: against vectors from pleccatives'
//! python (`python/check_powers.py vectors`, exact `fractions.Fraction`
//! arithmetic written separately), and the lean theorems checked on a grid.

use pleccative::{Arms, Frac, Sign, Size};

type A = Arms<Frac>;

fn parse(s: &str) -> Option<A> {
    if s == "none" {
        None
    } else {
        Some(s.parse().unwrap_or_else(|_| panic!("bad number {s}")))
    }
}

#[test]
fn against_python() {
    let data = include_str!("data/powers_vectors.txt");
    let mut counts = [0usize; 5];
    for line in data.lines().filter(|l| !l.starts_with('#')) {
        let w: Vec<&str> = line.split_whitespace().collect();
        match w[0] {
            "recip" => {
                assert_eq!(parse(w[1]).unwrap().recip(), parse(w[2]), "{line}");
                counts[0] += 1;
            }
            "div" => {
                let (x, y) = (parse(w[1]).unwrap(), parse(w[2]).unwrap());
                assert_eq!(x.checked_div(y), parse(w[3]), "{line}");
                counts[1] += 1;
            }
            "powi" => {
                let n: i32 = w[2].parse().unwrap();
                assert_eq!(parse(w[1]).unwrap().checked_powi(n), parse(w[3]), "{line}");
                counts[2] += 1;
            }
            "roots" => {
                let n: u32 = w[2].parse().unwrap();
                let want: Vec<A> = if w[3] == "-" {
                    vec![]
                } else {
                    w[3].split(',').map(|s| parse(s).unwrap()).collect()
                };
                assert_eq!(parse(w[1]).unwrap().roots(n), want, "{line}");
                counts[3] += 1;
            }
            "ratio" => {
                let (p, q): (i32, u32) = (w[2].parse().unwrap(), w[3].parse().unwrap());
                assert_eq!(
                    parse(w[1]).unwrap().checked_pow_ratio(p, q),
                    parse(w[4]),
                    "{line}"
                );
                counts[4] += 1;
            }
            op => panic!("unknown op {op}"),
        }
    }
    assert!(counts.iter().all(|&c| c > 50), "{counts:?}");
}

fn grid() -> Vec<A> {
    let mut v = vec![A::zero()];
    for s in Sign::ALL {
        for p in 1..=6 {
            for q in 1..=4 {
                let x = A::new(s, Frac::new(p, q).unwrap()).unwrap();
                if !v.contains(&x) {
                    v.push(x);
                }
            }
        }
    }
    v
}

#[test]
fn reciprocal_is_unique() {
    let g = grid();
    let one = A::pos(Frac::ONE);
    for &x in g.iter().filter(|x| !x.is_zero()) {
        let ys: Vec<A> = g.iter().copied().filter(|&y| x * y == one).collect();
        let r = x.recip().unwrap();
        assert_eq!(ys, if g.contains(&r) { vec![r] } else { vec![] });
        assert_eq!(r.recip(), Some(x));
    }
    assert_eq!(A::zero().recip(), None);
}

#[test]
fn fractions_add_the_school_way() {
    // a/b ⊙ c/d = (ad ⊙ bc)/(bd), and a/b = c/d iff ad = bc
    let ints: Vec<A> = std::iter::once(A::zero())
        .chain(
            Sign::ALL
                .iter()
                .flat_map(|&s| (1..=5).map(move |n| A::new(s, Frac::from(n)).unwrap())),
        )
        .collect();
    let nz: Vec<A> = ints.iter().copied().filter(|x| !x.is_zero()).collect();
    let mut equal = 0;
    for &a in &ints {
        for &b in &nz {
            for &c in &ints {
                for &d in &nz {
                    assert_eq!(a / b + c / d, (a * d + b * c) / (b * d));
                    let e = a / b == c / d;
                    equal += e as usize;
                    assert_eq!(e, a * d == b * c);
                }
            }
        }
    }
    assert!(equal > 1000);
    let f = |n| Frac::from(n);
    assert_eq!(
        A::plec(f(3)) / A::neg(f(2)),
        A::neg(Frac::new(3, 2).unwrap())
    );
    assert_eq!(A::plec(f(6)) / A::plec(f(2)), A::pos(f(3)));
}

#[test]
fn distributes() {
    let g = grid();
    for &x in g.iter().step_by(5) {
        for &y in g.iter().step_by(3) {
            for &z in g.iter().step_by(3) {
                assert_eq!(x * (y + z), x * y + x * z);
            }
        }
    }
}

#[test]
fn powers_and_roots() {
    for &x in &grid() {
        for n in 0..8u32 {
            let p = x.checked_pow(n).unwrap();
            assert_eq!(p.sign(), x.sign().pow(n));
            if n > 0 {
                let r = p.roots(n);
                assert!(r.contains(&x), "{x} not among the {n}-th roots of {p}");
                let want = if x.is_zero() || n % 3 != 0 { 1 } else { 3 };
                assert_eq!(r.len(), want);
            }
        }
        if !x.is_zero() {
            for m in -3..=3 {
                for n in -3..=3 {
                    assert_eq!(
                        x.checked_powi(m + n),
                        Some(x.checked_powi(m).unwrap() * x.checked_powi(n).unwrap())
                    );
                }
            }
            if x.sign() != Sign::Pos {
                assert!(x.checked_pow(3).unwrap().roots(3).len() == 3);
                assert!(x.roots(3).is_empty() && x.roots(6).is_empty());
            }
        }
    }
}

#[test]
fn float_sizes() {
    let x = Arms::neg(2.0f64);
    assert_eq!(x.checked_powi(-1), Some(Arms::plec(0.5)));
    let r = Arms::plec(2.0f64).roots(2);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].sign(), Sign::Neg);
    assert!((r[0].size() - 2f64.sqrt()).abs() < 1e-15);
    assert_eq!(Arms::pos(2.0f64).roots(3).len(), 3);
    assert_eq!(Arms::plec(2.0f64).checked_pow_ratio(1, 3), None);
}

#[test]
fn hypersums_with_fractions_have_no_parity() {
    use pleccative::Pile;
    let h = Frac::new(1, 2).unwrap();
    let pile = Pile::of([A::pos(h), A::neg(h), A::plec(h)]).unwrap();
    // radius 1/2 around 0, and every point of the ball is reachable
    assert!(pile.contains(A::zero()));
    assert!(pile.contains(A::plec(Frac::new(1, 4).unwrap())));
    assert!(!pile.contains(A::plec(Frac::new(3, 4).unwrap())));
}
