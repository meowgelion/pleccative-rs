//! exact fractions as sizes, and sizes you can divide.

use crate::size::Size;
use core::cmp::Ordering;
use core::fmt;
use core::str::FromStr;

/// a size you can divide by: `f64` and [`Frac`].
///
/// with one of these, [`Arms`](crate::Arms) gets reciprocals, division,
/// negative powers and roots.
pub trait DivSize: Size {
    /// `1 / self`. `None` for zero, or if it doesn't fit.
    fn checked_recip(self) -> Option<Self>;
    /// the non-negative `n`-th root. `None` if `n` is 0, or (for [`Frac`]) if
    /// the root isn't a fraction. for `f64` it's the float root.
    fn checked_root(self, n: u32) -> Option<Self>;
}

impl DivSize for f64 {
    fn checked_recip(self) -> Option<Self> {
        let r = 1.0 / self;
        (self != 0.0 && r.is_finite()).then_some(r)
    }
    fn checked_root(self, n: u32) -> Option<Self> {
        match n {
            0 => None,
            1 => Some(self),
            2 => Some(self.sqrt()),
            3 => Some(self.cbrt()),
            _ => Some(self.powf(1.0 / n as f64)),
        }
    }
}

/// an exact non-negative fraction `num / den`, always in lowest terms.
///
/// ```
/// use pleccative::{Arms, Frac};
///
/// let half = Frac::new(1, 2).unwrap();
/// let x = Arms::plec(Frac::from(3u64)) / Arms::neg(Frac::from(2u64));
/// assert_eq!(x, Arms::neg(Frac::new(3, 2).unwrap())); // |3 / −2 = −3/2
/// assert_eq!(Arms::plec(Frac::from(2u64)).recip(), Some(Arms::neg(half)));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Frac {
    num: u64,
    den: u64,
}

const fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

impl Frac {
    /// `num / den` in lowest terms. `None` if `den` is 0.
    pub fn new(num: u64, den: u64) -> Option<Frac> {
        Frac::from_wide(num as u128, den as u128)
    }

    /// reduce a wide fraction; `None` if the reduced form doesn't fit in `u64`s.
    fn from_wide(num: u128, den: u128) -> Option<Frac> {
        if den == 0 {
            return None;
        }
        if num == 0 {
            return Some(Frac { num: 0, den: 1 });
        }
        let g = gcd(num, den);
        let (n, d) = (num / g, den / g);
        Some(Frac {
            num: u64::try_from(n).ok()?,
            den: u64::try_from(d).ok()?,
        })
    }

    /// the numerator (lowest terms).
    pub const fn numer(self) -> u64 {
        self.num
    }

    /// the denominator (lowest terms, at least 1).
    pub const fn denom(self) -> u64 {
        self.den
    }

    /// is this a whole number?
    pub const fn is_integer(self) -> bool {
        self.den == 1
    }

    /// the nearest `f64`.
    pub fn to_f64(self) -> f64 {
        self.num as f64 / self.den as f64
    }

    /// `self` to the power `n`, or `None` if it doesn't fit.
    pub fn checked_pow(self, n: u32) -> Option<Frac> {
        Some(Frac {
            num: self.num.checked_pow(n)?,
            den: self.den.checked_pow(n)?,
        })
    }
}

/// the exact `n`-th root of `x`, if `x` is a perfect `n`-th power.
fn int_root(x: u64, n: u32) -> Option<u64> {
    if n == 0 {
        return None;
    }
    if x < 2 || n == 1 {
        return Some(x);
    }
    let guess = (x as f64).powf(1.0 / n as f64).round() as u64;
    let lo = guess.saturating_sub(1);
    (lo..=guess + 1).find(|&r| r.checked_pow(n) == Some(x))
}

impl From<u64> for Frac {
    fn from(n: u64) -> Frac {
        Frac { num: n, den: 1 }
    }
}

impl PartialOrd for Frac {
    fn partial_cmp(&self, other: &Frac) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Frac {
    fn cmp(&self, other: &Frac) -> Ordering {
        // u64 · u64 always fits in u128
        (self.num as u128 * other.den as u128).cmp(&(other.num as u128 * self.den as u128))
    }
}

impl fmt::Display for Frac {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

/// why a string didn't parse as a [`Frac`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseFracError;

impl fmt::Display for ParseFracError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "expected a fraction like 3, 3/2 or 1.25")
    }
}

impl std::error::Error for ParseFracError {}

impl FromStr for Frac {
    type Err = ParseFracError;
    /// `3`, `3/2`, or a decimal like `1.25` (read exactly, as 5/4).
    fn from_str(s: &str) -> Result<Frac, ParseFracError> {
        let s = s.trim();
        if let Some((a, b)) = s.split_once('/') {
            let n: u64 = a.trim().parse().map_err(|_| ParseFracError)?;
            let d: u64 = b.trim().parse().map_err(|_| ParseFracError)?;
            return Frac::new(n, d).ok_or(ParseFracError);
        }
        if let Some((a, b)) = s.split_once('.') {
            if b.is_empty() && a.is_empty() {
                return Err(ParseFracError);
            }
            if !b.bytes().all(|c| c.is_ascii_digit()) || b.len() > 19 {
                return Err(ParseFracError);
            }
            let whole: u128 = if a.is_empty() {
                0
            } else {
                a.parse().map_err(|_| ParseFracError)?
            };
            let scale = 10u128.pow(b.len() as u32);
            let part: u128 = if b.is_empty() {
                0
            } else {
                b.parse().map_err(|_| ParseFracError)?
            };
            let num = whole
                .checked_mul(scale)
                .and_then(|w| w.checked_add(part))
                .ok_or(ParseFracError)?;
            return Frac::from_wide(num, scale).ok_or(ParseFracError);
        }
        let n: u64 = s.parse().map_err(|_| ParseFracError)?;
        Ok(Frac::from(n))
    }
}

impl Size for Frac {
    const ZERO: Self = Frac { num: 0, den: 1 };
    const ONE: Self = Frac { num: 1, den: 1 };
    /// fractions can always be halved, so hypersums have no parity condition.
    const DISCRETE: bool = false;

    fn checked_add(self, other: Self) -> Option<Self> {
        let (a, b, c, d) = (
            self.num as u128,
            self.den as u128,
            other.num as u128,
            other.den as u128,
        );
        let num = (a * d).checked_add(c * b)?;
        Frac::from_wide(num, b * d)
    }
    fn sub_le(self, other: Self) -> Self {
        let (a, b, c, d) = (
            self.num as u128,
            self.den as u128,
            other.num as u128,
            other.den as u128,
        );
        // the result is at most self, so its reduced form fits
        Frac::from_wide(a * d - c * b, b * d).expect("a difference of fractions fits")
    }
    fn checked_mul(self, other: Self) -> Option<Self> {
        Frac::from_wide(
            self.num as u128 * other.num as u128,
            self.den as u128 * other.den as u128,
        )
    }
    fn max_value() -> Self {
        Frac::from(u64::MAX)
    }
    fn is_valid(self) -> bool {
        true
    }
    fn is_even(self) -> bool {
        true
    }
}

impl DivSize for Frac {
    fn checked_recip(self) -> Option<Self> {
        (self.num != 0).then_some(Frac {
            num: self.den,
            den: self.num,
        })
    }
    fn checked_root(self, n: u32) -> Option<Self> {
        Some(Frac {
            num: int_root(self.num, n)?,
            den: int_root(self.den, n)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basics() {
        let f = |n, d| Frac::new(n, d).unwrap();
        assert_eq!(f(2, 4), f(1, 2));
        assert_eq!(f(1, 2).checked_add(f(1, 3)), Some(f(5, 6)));
        assert_eq!(f(1, 2).sub_le(f(1, 3)), f(1, 6));
        assert_eq!(f(2, 3).checked_mul(f(9, 4)), Some(f(3, 2)));
        assert!(f(1, 3) < f(1, 2));
        assert_eq!("1.25".parse::<Frac>(), Ok(f(5, 4)));
        assert_eq!("3/6".parse::<Frac>(), Ok(f(1, 2)));
        assert_eq!(".5".parse::<Frac>(), Ok(f(1, 2)));
        assert_eq!("7".parse::<Frac>(), Ok(f(7, 1)));
        assert!("1/0".parse::<Frac>().is_err());
        assert_eq!(f(8, 27).checked_root(3), Some(f(2, 3)));
        assert_eq!(f(2, 1).checked_root(2), None);
        assert_eq!(f(3, 2).to_string(), "3/2");
        assert_eq!(Frac::new(1, 0), None);
        assert_eq!(Frac::from(u64::MAX).checked_add(Frac::ONE), None);
        assert_eq!(int_root(u64::MAX, 1), Some(u64::MAX));
        assert_eq!(int_root(1 << 62, 2), Some(1 << 31));
    }
}
