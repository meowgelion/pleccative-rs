//! reciprocals, division, negative and fractional powers, and roots.
//!
//! these need a size you can divide: `f64` or [`Frac`](crate::Frac). they all use
//! the cyclic product, where signs add as thirds of a turn. the facts behind them
//! (proved in lean in the pleccatives repo):
//!
//! * every nonzero number has exactly one reciprocal, `1/(s·a) = s⁻¹·(1/a)`,
//!   so `1/|2 = −½`
//! * every cube of a sign is `+`. so if 3 doesn't divide `n`, every number has
//!   exactly one `n`-th root; if 3 divides `n`, a positive number has three
//!   (one per ray) and anything else has none
//! * `x^(p/q)` makes sense for every `x` when 3 doesn't divide `q`, and only for
//!   positive `x` when it does

use crate::arms::Arms;
use crate::frac::DivSize;
use crate::sign::Sign;

impl<T: DivSize> Arms<T> {
    /// `1 / self`: the inverse sign (`|` and `−` swap) and the inverse size.
    /// `None` for zero.
    ///
    /// ```
    /// use pleccative::Arms;
    /// assert_eq!(Arms::plec(2.0).recip(), Some(Arms::neg(0.5)));
    /// ```
    pub fn recip(self) -> Option<Self> {
        Arms::new(self.sign().inv(), self.size().checked_recip()?)
    }

    /// `self / other`, which is `self · (1/other)`. `None` if `other` is zero
    /// or the result doesn't fit. same signs give `+`: `|6 / |2 = +3`.
    pub fn checked_div(self, other: Self) -> Option<Self> {
        self.checked_mul(other.recip()?)
    }

    /// `self` to a whole power, negative allowed: `x^(−n) = 1/xⁿ`.
    /// `None` for `0` to a negative power, or on overflow.
    pub fn checked_powi(self, n: i32) -> Option<Self> {
        let p = self.checked_pow(n.unsigned_abs())?;
        if n < 0 {
            p.recip()
        } else {
            Some(p)
        }
    }

    /// every `x` with `xⁿ = self`, sorted by sign (`+`, `|`, `−`).
    ///
    /// * if 3 doesn't divide `n`: exactly one root
    /// * if 3 divides `n`: three roots for a positive number, one on each ray,
    ///   and none for a number on `|` or `−`
    /// * zero has the one root 0, and `n = 0` gives no roots
    ///
    /// with [`Frac`](crate::Frac) sizes, a size that isn't a perfect `n`-th power
    /// has no exact root, so the list is empty.
    ///
    /// ```
    /// use pleccative::Arms;
    /// assert_eq!(Arms::neg(4.0).roots(2), vec![Arms::plec(2.0)]);          // √(−4) = |2
    /// assert_eq!(Arms::pos(8.0).roots(3).len(), 3);                         // +2, |2, −2
    /// assert!(Arms::plec(8.0).roots(3).is_empty());                         // ∛(|8): none
    /// ```
    pub fn roots(self, n: u32) -> Vec<Self> {
        if n == 0 {
            return Vec::new();
        }
        if self.is_zero() {
            return vec![self];
        }
        let size = match self.size().checked_root(n) {
            Some(r) => r,
            None => return Vec::new(),
        };
        match self.sign().root(n) {
            Some(s) => Arms::new(s, size).into_iter().collect(),
            None if self.sign() == Sign::Pos => Sign::ALL
                .iter()
                .filter_map(|&s| Arms::new(s, size))
                .collect(),
            None => Vec::new(),
        }
    }

    /// `self^(p/q)`, defined as the `q`-th root of `self^p`.
    ///
    /// when 3 doesn't divide `q` (in lowest terms) this works for every number,
    /// and the sign is `s^(p·q)`. when 3 divides `q`, only positive numbers have
    /// such powers, and this returns the positive one. no rule can give `|1` a
    /// power for every fraction: `|^(1/3)` would have to cube to `|1`, and every
    /// cube is `+`.
    ///
    /// `None` if `q` is 0, the power doesn't exist, it isn't exact (for
    /// [`Frac`](crate::Frac)), or it doesn't fit.
    ///
    /// ```
    /// use pleccative::{Arms, Frac};
    /// let f = |n| Frac::from(n);
    /// // (|4)^(1/2) = −2, and (|4)^(3/2) = (−2)³ = +8
    /// assert_eq!(Arms::plec(f(4)).checked_pow_ratio(1, 2), Some(Arms::neg(f(2))));
    /// assert_eq!(Arms::plec(f(4)).checked_pow_ratio(3, 2), Some(Arms::pos(f(8))));
    /// assert_eq!(Arms::plec(f(8)).checked_pow_ratio(1, 3), None);
    /// ```
    pub fn checked_pow_ratio(self, p: i32, q: u32) -> Option<Self> {
        if q == 0 {
            return None;
        }
        let g = gcd(p.unsigned_abs(), q);
        let (p, q) = (p / g as i32, q / g);
        if q % 3 == 0 && self.sign() != Sign::Pos {
            return None;
        }
        let size = self.size().checked_root(q)?;
        let base = Arms::new(Sign::Pos, size)?.checked_powi(p)?;
        // the sign: s^(p·q), since q² ≡ 1 (mod 3) when 3 ∤ q
        let e = (p as i64 * q as i64).rem_euclid(3) as u32;
        Arms::new(self.sign().pow(e), base.size())
    }
}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// `x / y` with a size you can divide. panics when `y` is zero or on overflow;
/// see [`Arms::checked_div`].
impl<T: DivSize> core::ops::Div for Arms<T> {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        self.checked_div(other)
            .expect("pleccative division by zero or overflow")
    }
}
