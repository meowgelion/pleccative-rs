//! tropical pleccatives: associative, and `+1` keeps both of its cancellers.
//!
//! the rule:
//!
//! * unequal sizes: the bigger one wins
//! * equal sizes, same ray: that number
//! * equal sizes, different rays: either of them, or anything strictly smaller on any ray
//!
//! proved associative for every real size in lean (`pleccative_real.t_assoc`), with
//! a closed form for any list ([`sum`]): look at the biggest size m and the rays
//! that reach it. one ray gives that number; two or more give those top numbers
//! plus everything smaller than m.
//!
//! here `0 ∈ (+1) ⊞ (−1)` and `0 ∈ (+1) ⊞ (|1)`. that's the pleccative wish, with
//! associativity. the price is unique negatives, so this isn't a hyperfield, and no
//! pleccative hyperfield can have this addition.

use crate::arms::Arms;
use crate::sign::Sign;
use crate::size::Size;

/// a set of numbers, as produced by tropical pleccative addition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TSet<T: Size> {
    /// exactly one number.
    One(Arms<T>),
    /// the numbers of size `size` on the rays marked in `tops` (at least two), plus
    /// 0 and everything with size strictly less than `size`.
    Fuzzy {
        /// which rays reach the top (indexed by [`Sign::index`]).
        tops: [bool; 3],
        /// the top size.
        size: T,
    },
}

impl<T: Size> TSet<T> {
    /// is `t` in the set?
    pub fn contains(&self, t: Arms<T>) -> bool {
        match *self {
            TSet::One(x) => x == t,
            TSet::Fuzzy { tops, size } => {
                t.size() < size || (t.size() == size && tops[t.sign().index() as usize])
            }
        }
    }
}

/// every value of `x ⊞ y`.
pub fn add<T: Size>(x: Arms<T>, y: Arms<T>) -> TSet<T> {
    sum([x, y])
}

/// every value of `x₁ ⊞ … ⊞ xₙ` (any bracketing gives the same set).
pub fn sum<T: Size, I: IntoIterator<Item = Arms<T>>>(items: I) -> TSet<T> {
    let mut m = T::ZERO;
    let mut tops = [false; 3];
    for x in items {
        if x.is_zero() {
            continue;
        }
        if x.size() > m {
            m = x.size();
            tops = [false; 3];
        }
        if x.size() == m {
            tops[x.sign().index() as usize] = true;
        }
    }
    let count = tops.iter().filter(|&&b| b).count();
    match count {
        0 => TSet::One(Arms::zero()),
        1 => {
            let s = Sign::ALL[tops.iter().position(|&b| b).expect("one top")];
            TSet::One(Arms::new(s, m).expect("valid"))
        }
        _ => TSet::Fuzzy { tops, size: m },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_cancellers() {
        let one = Arms::<u32>::pos(1);
        assert!(add(one, Arms::neg(1)).contains(Arms::zero()));
        assert!(add(one, Arms::plec(1)).contains(Arms::zero()));
        assert!(!add(one, one).contains(Arms::zero()));
        assert_eq!(add(one, one), TSet::One(one));
    }
}
