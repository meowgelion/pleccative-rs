//! the theorems from c-pleccatives, checked on this crate's code: by brute force on
//! small numbers, and on random ones.

use pleccative::k::{self, KPoly};
use pleccative::tropical;
use pleccative::{all_bracketings, Arms, Diff, Pile, Sign};

/// a tiny xorshift so the tests need no dependencies
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn sign(&mut self) -> Sign {
        Sign::ALL[self.below(3) as usize]
    }
}

fn small(max: u32) -> Vec<Arms<u32>> {
    let mut v = vec![Arms::zero()];
    for s in Sign::ALL {
        for n in 1..=max {
            v.push(Arms::new(s, n).unwrap());
        }
    }
    v
}

#[test]
fn associator_theorem_by_brute_force() {
    // brackets matter iff three rays and middle < outer sum, every triple of sizes ≤ 8
    let xs = small(8);
    for &x in &xs {
        for &y in &xs {
            for &z in &xs {
                let same = (x + y) + z == x + (y + z);
                assert_eq!(same, Arms::associates(x, y, z), "{x} {y} {z}");
            }
        }
    }
}

#[test]
fn associator_theorem_with_floats() {
    let mut r = Rng(1);
    for _ in 0..100_000 {
        // dyadic sizes: doubles hold them exactly, so no rounding gets in the way
        let mut f = || Arms::new(r.sign(), (r.below(1 << 20) as f64) / 1024.0).unwrap();
        let (x, y, z) = (f(), f(), f());
        assert_eq!((x + y) + z == x + (y + z), Arms::associates(x, y, z));
    }
}

#[test]
fn basic_laws() {
    let xs = small(7);
    for &x in &xs {
        assert_eq!(x + Arms::zero(), x);
        if let Some((a, b)) = x.cancellers() {
            assert_eq!(x + a, Arms::zero());
            assert_eq!(x + b, Arms::zero());
            assert_ne!(a, b);
        }
        for &y in &xs {
            assert_eq!(x + y, y + x);
            // subtraction: every answer works, and nothing else does
            let answers = match x.difference(y).unwrap() {
                Diff::One(d) => vec![d],
                Diff::Two(d, e) => vec![d, e],
            };
            for &d in &xs {
                let works = y + d == x;
                assert_eq!(works, answers.contains(&d), "{x} - {y} vs {d}");
            }
            // the cyclic product distributes over pleccative addition
            for &a in &xs {
                assert_eq!(a * (x + y), a * x + a * y);
            }
        }
    }
}

/// the pile ball, checked against solving the cancellation equations directly
#[test]
fn pile_contains_is_the_cancellation_test() {
    let xs = small(6);
    for p in 0..9u32 {
        for n in 0..9u32 {
            for q in 0..9u32 {
                let pile = Pile::from_totals(p, q, n).unwrap();
                for &x in &xs {
                    let mut t = [p as i64, q as i64, n as i64];
                    if !x.is_zero() {
                        t[x.sign().index() as usize] -= x.size() as i64;
                    }
                    // u: +/| , v: +/-, w: |/-   (2u = t0 + t1 - t2 etc)
                    let (a, b, c) = (t[0] + t[1] - t[2], t[0] + t[2] - t[1], t[1] + t[2] - t[0]);
                    let solvable =
                        t.iter().all(|&v| v >= 0) && a >= 0 && b >= 0 && c >= 0 && a % 2 == 0;
                    assert_eq!(pile.contains(x), solvable, "pile ({p},{q},{n}) and {x}");
                }
            }
        }
    }
}

/// every bracketing lands in the ball, and once numbers are split into units the
/// bracketings fill it (sound and complete)
#[test]
fn bracketings_fill_the_ball() {
    let mut r = Rng(7);
    for _ in 0..300 {
        let len = 1 + r.below(4) as usize;
        let xs: Vec<Arms<u32>> = (0..len)
            .map(|_| Arms::new(r.sign(), r.below(3) as u32).unwrap())
            .collect();
        let pile = Pile::of(xs.clone()).unwrap();
        for v in all_bracketings(&xs) {
            assert!(pile.contains(v), "{v} from {xs:?}");
        }
        // split into units: every ball point is the value of some order and
        // bracketing of the units
        let units: Vec<Arms<u32>> = xs
            .iter()
            .flat_map(|x| {
                std::iter::repeat(Arms::new(x.sign(), 1).unwrap()).take(x.size() as usize)
            })
            .collect();
        if units.len() <= 6 {
            let mut reach = Vec::new();
            for order in orders(&units) {
                for v in all_bracketings(&order) {
                    if !reach.contains(&v) {
                        reach.push(v);
                    }
                }
            }
            for x in small(8) {
                if pile.contains(x) {
                    assert!(reach.contains(&x), "{x} not reached from {units:?}");
                }
            }
        }
    }
}

/// every distinct ordering of a list (it has repeats, so skip duplicates)
fn orders(xs: &[Arms<u32>]) -> Vec<Vec<Arms<u32>>> {
    if xs.len() <= 1 {
        return vec![xs.to_vec()];
    }
    let mut out = Vec::new();
    let mut seen: Vec<Arms<u32>> = Vec::new();
    for i in 0..xs.len() {
        if seen.contains(&xs[i]) {
            continue;
        }
        seen.push(xs[i]);
        let mut rest = xs.to_vec();
        let first = rest.remove(i);
        for mut tail in orders(&rest) {
            tail.insert(0, first);
            out.push(tail);
        }
    }
    out
}

#[test]
fn balance_is_the_center_and_reals_have_no_parity() {
    let pile = Pile::from_totals(2.0f64, 1.0, 1.0).unwrap();
    assert_eq!(pile.balance(), Arms::pos(1.0));
    assert!(pile.contains(Arms::pos(1.0))); // the integer pile (2,1,1) can't do this
    assert!(!Pile::from_totals(2u32, 1, 1)
        .unwrap()
        .contains(Arms::pos(1)));
}

#[test]
fn three_numbers_land_on_the_sphere() {
    let mut r = Rng(3);
    for _ in 0..20_000 {
        let (a, b, c) = (
            1 + r.below(50) as u32,
            1 + r.below(50) as u32,
            1 + r.below(50) as u32,
        );
        let pile = Pile::from_totals(a, c, b).unwrap();
        let xs = [Arms::pos(a), Arms::neg(b), Arms::plec(c)];
        for v in all_bracketings(&xs) {
            assert_eq!(v.distance(pile.balance()), Some(pile.radius()));
        }
    }
}

/// K and tropical pleccatives: the closed form agrees with adding two at a time,
/// in both bracketings, on a grid (sets taken over a finer grid)
fn grid(max: u32, step: u32) -> Vec<Arms<u32>> {
    let mut v = vec![Arms::zero()];
    for s in Sign::ALL {
        for n in (step..=max).step_by(step as usize) {
            v.push(Arms::new(s, n).unwrap());
        }
    }
    v
}

#[test]
fn k_and_tropical_are_associative_on_a_grid() {
    let g = grid(10, 2);
    let fine = grid(12, 1);
    let kset = |s: k::KSet<u32>| -> Vec<Arms<u32>> {
        fine.iter().copied().filter(|&t| s.contains(t)).collect()
    };
    let tset = |s: tropical::TSet<u32>| -> Vec<Arms<u32>> {
        fine.iter().copied().filter(|&t| s.contains(t)).collect()
    };
    for &x in &g {
        for &y in &g {
            for &z in &g {
                // K
                let mut left: Vec<Arms<u32>> = kset(k::add(x, y))
                    .into_iter()
                    .flat_map(|v| kset(k::add(v, z)))
                    .collect();
                let mut right: Vec<Arms<u32>> = kset(k::add(y, z))
                    .into_iter()
                    .flat_map(|v| kset(k::add(x, v)))
                    .collect();
                let mut closed = kset(k::sum([x, y, z]));
                for v in [&mut left, &mut right, &mut closed] {
                    v.sort_by_key(|a| (a.sign(), a.size()));
                    v.dedup();
                }
                assert_eq!(left, right);
                assert_eq!(left, closed);
                // tropical
                let mut left: Vec<Arms<u32>> = tset(tropical::add(x, y))
                    .into_iter()
                    .flat_map(|v| tset(tropical::add(v, z)))
                    .collect();
                let mut right: Vec<Arms<u32>> = tset(tropical::add(y, z))
                    .into_iter()
                    .flat_map(|v| tset(tropical::add(x, v)))
                    .collect();
                let mut closed = tset(tropical::sum([x, y, z]));
                for v in [&mut left, &mut right, &mut closed] {
                    v.sort_by_key(|a| (a.sign(), a.size()));
                    v.dedup();
                }
                assert_eq!(left, right);
                assert_eq!(left, closed);
            }
        }
    }
}

/// root multiplicities over K against c-pleccatives' python, which computed them
/// from the baker–lorscheid definition by searching every quotient
#[test]
fn k_multiplicities_match_the_python_search() {
    let parse = |t: &str| -> Arms<f64> {
        if t == "0" {
            return Arms::zero();
        }
        let (s, e) = t.split_once(':').unwrap();
        let sign = Sign::from_index(s.parse().unwrap());
        Arms::new(sign, 2f64.powi(e.parse().unwrap())).unwrap()
    };
    let mut n = 0;
    for line in include_str!("data/poly_k_cases.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let parts: Vec<&str> = line.split('|').map(str::trim).collect();
        let coeffs = parts[0].split_whitespace().map(parse).collect();
        let poly = KPoly::new(coeffs);
        let a = parse(parts[1]);
        let m: usize = parts[2].parse().unwrap();
        assert_eq!(poly.is_root(a), Some(true), "{line}");
        assert_eq!(poly.multiplicity(a), Some(m), "{line}");
        // and roots() finds it
        assert!(
            poly.roots().iter().any(|&(r, mm)| r.sign() == a.sign()
                && (r.size() / a.size() - 1.0).abs() < 1e-9
                && mm == m),
            "{line}"
        );
        n += 1;
    }
    assert_eq!(n, 761);
}

#[test]
fn fold_settles_to_mean_three() {
    // the running total of a long random fold has size ~ Exp(1/3), mean 3
    let mut r = Rng(11);
    let mut total = 0.0;
    let runs = 20_000;
    for _ in 0..runs {
        let xs = (0..300).map(|_| {
            let u = (r.below(1 << 52) as f64 + 0.5) / (1u64 << 52) as f64;
            Arms::new(r.sign(), -u.ln()).unwrap()
        });
        total += Arms::fold(xs).unwrap().size();
    }
    let mean = total / runs as f64;
    assert!((mean - 3.0).abs() < 0.1, "mean {mean}");
}
