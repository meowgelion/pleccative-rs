//! numbers on the arms: a sign and a size, three rays glued at one zero.

use crate::sign::Sign;
use crate::size::Size;
use core::fmt;
use core::str::FromStr;

/// a pleccative number: a sign and a size, with one shared zero.
///
/// `+3`, `|3` and `-3` are three different numbers of size 3. every size-0 number
/// is the same number, [`Arms::zero`], which carries the sign `+` internally.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arms<T: Size> {
    sign: Sign,
    size: T,
}

impl<T: Size + Eq> Eq for Arms<T> {}

impl<T: Size + core::hash::Hash> core::hash::Hash for Arms<T> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.sign.hash(state);
        self.size.hash(state);
    }
}

/// the result of a subtraction `x − y`: one or two answers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Diff<T: Size> {
    /// exactly one number `d` with `y + d = x`.
    One(Arms<T>),
    /// two of them. happens when `x` is on `y`'s ray but smaller (or zero):
    /// `|1 − |2` is `+1` or `−1`.
    Two(Arms<T>, Arms<T>),
}

impl<T: Size> Arms<T> {
    /// a number from a sign and a size. `None` only for an invalid `f64`
    /// (negative, NaN or infinite). a size of 0 gives zero, whatever the sign.
    pub fn new(sign: Sign, size: T) -> Option<Self> {
        if !size.is_valid() {
            return None;
        }
        Some(Self::raw(sign, size))
    }

    fn raw(sign: Sign, size: T) -> Self {
        if size == T::ZERO {
            Arms {
                sign: Sign::Pos,
                size: T::ZERO,
            }
        } else {
            Arms { sign, size }
        }
    }

    /// zero.
    pub fn zero() -> Self {
        Arms {
            sign: Sign::Pos,
            size: T::ZERO,
        }
    }

    /// `+n`. panics on an invalid float.
    pub fn pos(n: T) -> Self {
        Self::new(Sign::Pos, n).expect("invalid size")
    }

    /// `|n`. panics on an invalid float.
    pub fn plec(n: T) -> Self {
        Self::new(Sign::Plec, n).expect("invalid size")
    }

    /// `−n`. panics on an invalid float.
    pub fn neg(n: T) -> Self {
        Self::new(Sign::Neg, n).expect("invalid size")
    }

    /// the sign (zero reports `+`).
    pub fn sign(self) -> Sign {
        self.sign
    }

    /// the size.
    pub fn size(self) -> T {
        self.size
    }

    /// is this zero?
    pub fn is_zero(self) -> bool {
        self.size == T::ZERO
    }

    /// pleccative addition, written `⊙` in the docs: same ray, the sizes add;
    /// different rays, the bigger size wins by the difference; a tie is 0.
    ///
    /// it's commutative and 0 is its identity, but it is **not associative**.
    /// brackets matter exactly when [`Arms::associates`] says so.
    /// `None` if the sizes overflow.
    pub fn checked_comb(self, other: Self) -> Option<Self> {
        if self.is_zero() {
            return Some(other);
        }
        if other.is_zero() {
            return Some(self);
        }
        if self.sign == other.sign {
            return self
                .size
                .checked_add(other.size)
                .map(|s| Self::raw(self.sign, s));
        }
        Some(if self.size > other.size {
            Self::raw(self.sign, self.size.sub_le(other.size))
        } else if other.size > self.size {
            Self::raw(other.sign, other.size.sub_le(self.size))
        } else {
            Self::zero()
        })
    }

    /// pleccative addition that saturates at the largest size instead of overflowing.
    pub fn saturating_comb(self, other: Self) -> Self {
        self.checked_comb(other)
            .unwrap_or_else(|| Self::raw(self.sign, T::max_value()))
    }

    /// do the brackets matter? `(x ⊙ y) ⊙ z == x ⊙ (y ⊙ z)` holds unless all three
    /// are nonzero, on three different rays, and the middle size is smaller than
    /// the outer two combined. (the associator theorem, proved in lean.)
    pub fn associates(x: Self, y: Self, z: Self) -> bool {
        let three = !x.is_zero()
            && !y.is_zero()
            && !z.is_zero()
            && x.sign != y.sign
            && y.sign != z.sign
            && x.sign != z.sign;
        if !three {
            return true;
        }
        match x.size.checked_add(z.size) {
            Some(s) => y.size >= s,
            None => false, // a + c overflowed, so it's certainly bigger than b
        }
    }

    /// the two numbers that cancel `self`: same size, the other two rays.
    /// (in anything associative a number has one opposite; here there are two.)
    /// `None` for zero.
    pub fn cancellers(self) -> Option<(Self, Self)> {
        if self.is_zero() {
            return None;
        }
        let a = self.sign.rot();
        let b = a.rot();
        Some((Self::raw(a, self.size), Self::raw(b, self.size)))
    }

    /// subtraction as a set: every `d` with `other ⊙ d == self`.
    /// always one or two answers. `None` only on overflow.
    pub fn difference(self, other: Self) -> Option<Diff<T>> {
        if other.is_zero() {
            return Some(Diff::One(self));
        }
        if !self.is_zero() && self.sign != other.sign {
            // crossing rays: +3 − |2 = +5
            return self
                .size
                .checked_add(other.size)
                .map(|s| Diff::One(Self::raw(self.sign, s)));
        }
        if !self.is_zero() && self.size >= other.size {
            return Some(Diff::One(Self::raw(
                other.sign,
                self.size.sub_le(other.size),
            )));
        }
        // undershoot (or self = 0): one answer on each of the other two rays
        let d = if self.is_zero() {
            other.size
        } else {
            other.size.sub_le(self.size)
        };
        let a = other.sign.rot();
        Some(Diff::Two(Self::raw(a, d), Self::raw(a.rot(), d)))
    }

    /// the cyclic product: signs multiply (`|·| = −`), sizes multiply.
    /// `None` on overflow.
    pub fn checked_mul(self, other: Self) -> Option<Self> {
        self.size
            .checked_mul(other.size)
            .map(|s| Self::raw(self.sign.mul(other.sign), s))
    }

    /// `self` to the power `n`: the sign goes round every three steps
    /// (`(|2)² = −4`, `(|2)³ = +8`), the size is raised to `n`. `None` on overflow.
    pub fn checked_pow(self, n: u32) -> Option<Self> {
        let mut size = T::ONE;
        for _ in 0..n {
            size = size.checked_mul(self.size)?;
        }
        Some(Self::raw(self.sign.pow(n), size))
    }

    /// multiply by `|1`: turn to the next ray.
    pub fn rot(self) -> Self {
        Self::raw(self.sign.rot(), self.size)
    }

    /// swap `+` and `−` (a symmetry of addition).
    pub fn swap(self) -> Self {
        Self::raw(self.sign.swap(), self.size)
    }

    /// distance on the tripod: along a ray it's the difference of sizes, across
    /// rays you walk through 0. `None` on overflow.
    pub fn distance(self, other: Self) -> Option<T> {
        if self.is_zero() || other.is_zero() || self.sign == other.sign {
            Some(if self.size >= other.size {
                self.size.sub_le(other.size)
            } else {
                other.size.sub_le(self.size)
            })
        } else {
            self.size.checked_add(other.size)
        }
    }

    /// fold a list left to right: `((x₁ ⊙ x₂) ⊙ x₃) ⊙ …`. `None` on overflow.
    pub fn fold<I: IntoIterator<Item = Self>>(items: I) -> Option<Self> {
        items
            .into_iter()
            .try_fold(Self::zero(), |acc, x| acc.checked_comb(x))
    }
}

/// `x + y` is pleccative addition. it panics on overflow, like integer `+` in a
/// debug build. use [`Arms::checked_comb`] or [`Arms::saturating_comb`] to avoid that.
impl<T: Size> core::ops::Add for Arms<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        self.checked_comb(other)
            .expect("pleccative addition overflowed")
    }
}

/// `x * y` is the cyclic product. panics on overflow; see [`Arms::checked_mul`].
impl<T: Size> core::ops::Mul for Arms<T> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        self.checked_mul(other)
            .expect("pleccative multiplication overflowed")
    }
}

impl<T: Size> fmt::Display for Arms<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_zero() {
            write!(f, "0")
        } else {
            write!(f, "{}{}", self.sign, self.size)
        }
    }
}

/// why a string didn't parse as a number on the arms.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseArmsError;

impl fmt::Display for ParseArmsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "expected a number like 3, +3, |3, -3 or −3")
    }
}

impl std::error::Error for ParseArmsError {}

impl<T: Size + FromStr> FromStr for Arms<T> {
    type Err = ParseArmsError;
    /// `3` and `+3` are plus three, `|3` is plec three, `-3` or `−3` is minus three.
    fn from_str(s: &str) -> Result<Self, ParseArmsError> {
        let s = s.trim();
        let (sign, rest) = if let Some(r) = s.strip_prefix('|') {
            (Sign::Plec, r)
        } else if let Some(r) = s.strip_prefix('-').or_else(|| s.strip_prefix('−')) {
            (Sign::Neg, r)
        } else if let Some(r) = s.strip_prefix('+') {
            (Sign::Pos, r)
        } else {
            (Sign::Pos, s)
        };
        let size: T = rest.trim().parse().map_err(|_| ParseArmsError)?;
        Arms::new(sign, size).ok_or(ParseArmsError)
    }
}

/// every value that some bracketing of `items` (in this order) can give.
/// there are Catalan-many bracketings, so keep the list short (≤ 12 or so).
pub fn all_bracketings<T: Size>(items: &[Arms<T>]) -> Vec<Arms<T>> {
    fn go<T: Size>(xs: &[Arms<T>], out: &mut Vec<Arms<T>>) {
        if xs.len() == 1 {
            out.push(xs[0]);
            return;
        }
        for k in 1..xs.len() {
            let mut left = Vec::new();
            let mut right = Vec::new();
            go(&xs[..k], &mut left);
            go(&xs[k..], &mut right);
            for &l in &left {
                for &r in &right {
                    if let Some(v) = l.checked_comb(r) {
                        if !out.contains(&v) {
                            out.push(v);
                        }
                    }
                }
            }
        }
    }
    let mut out = Vec::new();
    if items.is_empty() {
        out.push(Arms::zero());
    } else {
        go(items, &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rules() {
        let p = Arms::<u32>::pos;
        let q = Arms::<u32>::plec;
        let n = Arms::<u32>::neg;
        assert_eq!(q(1) + q(2), q(3));
        assert_eq!(q(5) + p(4), q(1));
        assert_eq!(q(4) + p(5), p(1));
        assert_eq!(q(4) + n(4), Arms::zero());
        // brackets matter
        assert_eq!((q(5) + p(4)) + n(4), n(3));
        assert_eq!((p(4) + n(4)) + q(5), q(5));
        assert!(!Arms::associates(q(5), p(4), n(4)));
    }

    #[test]
    fn parse_and_print() {
        for s in ["0", "+3", "|3", "-3"] {
            let x: Arms<u8> = s.parse().unwrap();
            assert_eq!(x.to_string(), s);
        }
        assert_eq!("−7".parse::<Arms<u8>>().unwrap(), Arms::neg(7));
        assert_eq!("| 2".parse::<Arms<u8>>().unwrap(), Arms::plec(2));
        assert!("x3".parse::<Arms<u8>>().is_err());
        assert!("-1.5".parse::<Arms<f64>>().is_ok());
        assert!(Arms::new(Sign::Pos, f64::NAN).is_none());
    }

    #[test]
    fn subtraction() {
        let q = Arms::<u8>::plec;
        assert_eq!(q(2).difference(q(1)), Some(Diff::One(q(1))));
        assert_eq!(
            q(1).difference(q(2)),
            Some(Diff::Two(Arms::neg(1), Arms::pos(1)))
        );
        assert_eq!(Arms::pos(3).difference(q(2)), Some(Diff::One(Arms::pos(5))));
    }
}
