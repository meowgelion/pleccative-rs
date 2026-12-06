//! the pleccative hyperfield: one axiom list, an exhaustive checker, two examples.
//!
//! ordinary addition can't be fixed: in anything associative a number has one
//! opposite, and `+1` has two. multivalued addition can be associative, though.
//! a **pleccative hyperfield** is a hyperfield (krasner, viro, baker–bowler) plus a
//! *turn* `w` with `w³ = 1` and `w ≠ 1`. the three rays through `x` are `x`, `w·x`
//! and `w²·x`.
//!
//! what every one of them satisfies (proved in lean, `pleccative_real.algebra`):
//! the turn never cancels 1 (`0 ∉ 1 ⊞ w`, `0 ∉ 1 ⊞ w²`), and the real `−1` is
//! either 1 itself or a fourth sign. [`check_axioms`] checks a finite structure
//! against the whole list.

use crate::f4::F4;
use crate::sign::Sign;
use core::fmt::Debug;

/// a finite structure that might be a pleccative hyperfield.
pub trait FiniteHyperfield: Copy + Eq + Debug {
    /// every element.
    fn elements() -> Vec<Self>;
    /// 0
    fn zero() -> Self;
    /// 1
    fn one() -> Self;
    /// the turn w
    fn turn() -> Self;
    /// every possible value of `a ⊞ b`.
    fn add(a: Self, b: Self) -> Vec<Self>;
    /// `a · b`
    fn mul(a: Self, b: Self) -> Self;
    /// the negative `−a`.
    fn neg(a: Self) -> Self;
}

fn same_set<H: FiniteHyperfield>(a: &[H], b: &[H]) -> bool {
    a.iter().all(|x| b.contains(x)) && b.iter().all(|x| a.contains(x))
}

/// check every axiom of a pleccative hyperfield, exhaustively. returns the first
/// one that fails, with a counterexample.
pub fn check_axioms<H: FiniteHyperfield>() -> Result<(), String> {
    let els = H::elements();
    let (z, one, w) = (H::zero(), H::one(), H::turn());
    let set_add = |a: &[H], c: H| -> Vec<H> {
        let mut out = Vec::new();
        for &x in a {
            for y in H::add(x, c) {
                if !out.contains(&y) {
                    out.push(y);
                }
            }
        }
        out
    };
    for &a in &els {
        if !same_set(&H::add(z, a), &[a]) {
            return Err(format!("0 ⊞ {a:?} should be {{{a:?}}}"));
        }
        if H::mul(one, a) != a || H::mul(z, a) != z {
            return Err(format!("1·{a:?} or 0·{a:?} is wrong"));
        }
        if a != z && !els.iter().any(|&b| H::mul(a, b) == one) {
            return Err(format!("{a:?} has no inverse"));
        }
        for &b in &els {
            if !same_set(&H::add(a, b), &H::add(b, a)) {
                return Err(format!("⊞ not commutative at {a:?}, {b:?}"));
            }
            if H::mul(a, b) != H::mul(b, a) {
                return Err(format!("· not commutative at {a:?}, {b:?}"));
            }
            if H::add(a, b).contains(&z) != (b == H::neg(a)) {
                return Err(format!(
                    "0 ∈ {a:?} ⊞ {b:?} should hold exactly when {b:?} = −{a:?}"
                ));
            }
            for &c in &els {
                let left = set_add(&H::add(a, b), c);
                let right = set_add(&H::add(b, c), a);
                if !same_set(&left, &right) {
                    return Err(format!("⊞ not associative at {a:?}, {b:?}, {c:?}"));
                }
                if H::mul(H::mul(a, b), c) != H::mul(a, H::mul(b, c)) {
                    return Err(format!("· not associative at {a:?}, {b:?}, {c:?}"));
                }
                if H::add(a, b).contains(&c) && !H::add(c, H::neg(a)).contains(&b) {
                    return Err(format!("not reversible: {c:?} ∈ {a:?} ⊞ {b:?}"));
                }
                for t in H::add(b, c) {
                    if !H::add(H::mul(a, b), H::mul(a, c)).contains(&H::mul(a, t)) {
                        return Err(format!("not distributive at {a:?}, {b:?}, {c:?}"));
                    }
                }
            }
        }
    }
    if z == one {
        return Err("0 = 1".into());
    }
    if H::mul(w, H::mul(w, w)) != one || w == one {
        return Err("the turn needs w³ = 1 and w ≠ 1".into());
    }
    Ok(())
}

/// the turn never cancels 1 (true in every pleccative hyperfield; this checks it).
pub fn turn_never_cancels<H: FiniteHyperfield>() -> bool {
    let w = H::turn();
    !H::add(H::one(), w).contains(&H::zero())
        && !H::add(H::one(), H::mul(w, w)).contains(&H::zero())
}

impl FiniteHyperfield for F4 {
    fn elements() -> Vec<Self> {
        F4::ALL.to_vec()
    }
    fn zero() -> Self {
        F4::Zero
    }
    fn one() -> Self {
        F4::ONE
    }
    fn turn() -> Self {
        F4::S(Sign::Plec)
    }
    fn add(a: Self, b: Self) -> Vec<Self> {
        vec![a + b]
    }
    fn mul(a: Self, b: Self) -> Self {
        a * b
    }
    fn neg(a: Self) -> Self {
        a
    }
}

/// V: the seven-element sign hyperfield. 0 and six signs `(−1)ⁿ·wʲ`.
/// signs at different angles add to either one, opposite signs to anything, equal
/// signs stay put. here `−1` is a genuine fourth sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum V {
    /// 0
    Zero,
    /// `(−1)^minus · w^turn`, `turn` in 0..3
    S {
        /// is there a factor of −1?
        minus: bool,
        /// the power of w (0, 1 or 2)
        turn: u8,
    },
}

impl FiniteHyperfield for V {
    fn elements() -> Vec<Self> {
        let mut v = vec![V::Zero];
        for minus in [false, true] {
            for turn in 0..3 {
                v.push(V::S { minus, turn });
            }
        }
        v
    }
    fn zero() -> Self {
        V::Zero
    }
    fn one() -> Self {
        V::S {
            minus: false,
            turn: 0,
        }
    }
    fn turn() -> Self {
        V::S {
            minus: false,
            turn: 1,
        }
    }
    fn add(a: Self, b: Self) -> Vec<Self> {
        match (a, b) {
            (V::Zero, y) => vec![y],
            (x, V::Zero) => vec![x],
            (V::S { minus: n, turn: j }, V::S { minus: m, turn: k }) => {
                if j == k {
                    if n == m {
                        vec![a]
                    } else {
                        V::elements()
                    }
                } else {
                    vec![a, b]
                }
            }
        }
    }
    fn mul(a: Self, b: Self) -> Self {
        match (a, b) {
            (V::S { minus: n, turn: j }, V::S { minus: m, turn: k }) => V::S {
                minus: n ^ m,
                turn: (j + k) % 3,
            },
            _ => V::Zero,
        }
    }
    fn neg(a: Self) -> Self {
        match a {
            V::Zero => V::Zero,
            V::S { minus, turn } => V::S {
                minus: !minus,
                turn,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f4_and_v_are_pleccative_hyperfields() {
        assert_eq!(check_axioms::<F4>(), Ok(()));
        assert_eq!(check_axioms::<V>(), Ok(()));
        assert!(turn_never_cancels::<F4>());
        assert!(turn_never_cancels::<V>());
        // −1 is 1 in F4, a new sign in V
        assert_eq!(F4::neg(F4::one()), F4::one());
        assert_ne!(V::neg(V::one()), V::one());
    }

    /// a structure that breaks an axiom gets caught
    #[test]
    fn checker_catches_a_broken_one() {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        struct Bad(F4);
        impl FiniteHyperfield for Bad {
            fn elements() -> Vec<Self> {
                F4::ALL.iter().map(|&x| Bad(x)).collect()
            }
            fn zero() -> Self {
                Bad(F4::Zero)
            }
            fn one() -> Self {
                Bad(F4::ONE)
            }
            fn turn() -> Self {
                Bad(F4::S(Sign::Plec))
            }
            // +1 cancels |1 too: exactly the stipulation no hyperfield can have
            fn add(a: Self, b: Self) -> Vec<Self> {
                let mut v = vec![Bad(a.0 + b.0)];
                if (a.0, b.0) == (F4::ONE, F4::S(Sign::Plec))
                    || (b.0, a.0) == (F4::ONE, F4::S(Sign::Plec))
                {
                    v.push(Bad(F4::Zero));
                }
                v
            }
            fn mul(a: Self, b: Self) -> Self {
                Bad(a.0 * b.0)
            }
            fn neg(a: Self) -> Self {
                a
            }
        }
        assert!(check_axioms::<Bad>().is_err());
    }
}
