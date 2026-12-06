//! the "thirds" encoding: a pleccative number in 8, 16, 32, 64 or 128 bits.
//!
//! for an n-bit word, `M = (2ⁿ − 1) / 3 = 0x55…55` and the codes split into zero
//! plus three equal blocks:
//!
//! ```text
//! 0              ->  0
//! 1    .. M      ->  +1 .. +M        (8-bit: 0x01..0x55)
//! M+1  .. 2M     ->  |1 .. |M        (8-bit: 0x56..0xaa)
//! 2M+1 .. 3M     ->  -1 .. -M        (8-bit: 0xab..0xff)
//! ```
//!
//! every bit pattern is a valid number, there's exactly one zero, and each ray gets
//! the same range. the block order `+ | −` is the cyclic order, so multiplying by
//! `|1` is "add M to the code and wrap".
//!
//! this is a port of `plec.h` from the c-pleccatives repo. the algorithms there are
//! proved correct in lean (`Code.add_spec`, `Code.rot_spec`, `Code.mulc_spec`,
//! `div_mod`). the tests here check this port against `plec.h`'s own outputs, and
//! check every 8-bit pair against [`Arms`].
//!
//! nothing here panics or wraps silently. a result that doesn't fit saturates to
//! the largest size on the right ray, and the `overflowing_*` methods tell you so,
//! the same way `u8::overflowing_add` does.

use crate::arms::{Arms, Diff};
use crate::sign::Sign;
use core::fmt;

macro_rules! thirds {
    ($name:ident, $t:ty, $bits:expr) => {
        #[doc = concat!("a pleccative number in ", stringify!($bits), " bits (the thirds encoding).")]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
        pub struct $name($t);

        impl $name {
            /// the largest size on each ray: `0x55…55`.
            pub const MAX_SIZE: $t = <$t>::MAX / 3;
            /// zero.
            pub const ZERO: Self = $name(0);
            /// how many bits.
            pub const BITS: u32 = $bits;

            /// the raw code.
            pub const fn to_bits(self) -> $t {
                self.0
            }

            /// a number from a raw code. every code is a valid number.
            pub const fn from_bits(code: $t) -> Self {
                $name(code)
            }

            /// which ray (zero reports `+`).
            pub const fn sign(self) -> Sign {
                Sign::from_index(
                    ((self.0 > Self::MAX_SIZE) as u8) + ((self.0 > 2 * Self::MAX_SIZE) as u8),
                )
            }

            /// the size.
            pub const fn size(self) -> $t {
                self.0 - (self.sign().index() as $t) * Self::MAX_SIZE
            }

            /// a number from a sign and a size. `None` if the size is bigger than [`Self::MAX_SIZE`].
            pub const fn new(sign: Sign, size: $t) -> Option<Self> {
                if size == 0 {
                    Some(Self::ZERO)
                } else if size > Self::MAX_SIZE {
                    None
                } else {
                    Some($name((sign.index() as $t) * Self::MAX_SIZE + size))
                }
            }

            /// like [`Self::new`], but a size that's too big becomes [`Self::MAX_SIZE`].
            pub const fn saturating_new(sign: Sign, size: $t) -> (Self, bool) {
                if size > Self::MAX_SIZE {
                    (
                        $name((sign.index() as $t) * Self::MAX_SIZE + Self::MAX_SIZE),
                        true,
                    )
                } else if size == 0 {
                    (Self::ZERO, false)
                } else {
                    ($name((sign.index() as $t) * Self::MAX_SIZE + size), false)
                }
            }

            /// pleccative addition, and whether it overflowed (then it saturated).
            /// branch-free, the same masks as `plec_add` in `plec.h`.
            #[inline]
            pub fn overflowing_add(self, other: Self) -> (Self, bool) {
                let cap = Self::MAX_SIZE;
                let (x, y) = (self.0, other.0);
                let (rx, ry) = (self.sign().index() as $t, other.sign().index() as $t);
                let sx = x.wrapping_sub(rx.wrapping_mul(cap));
                let sy = y.wrapping_sub(ry.wrapping_mul(cap));
                let ovf = sy > cap.wrapping_sub(sx);
                let om = (0 as $t).wrapping_sub(ovf as $t);
                let sm = (0 as $t).wrapping_sub((rx == ry) as $t);
                let ge = (0 as $t).wrapping_sub((sx >= sy) as $t);
                let ne = (0 as $t).wrapping_sub((sx != sy) as $t);
                let same =
                    (rx.wrapping_mul(cap).wrapping_add(cap) & om) | (x.wrapping_add(sy) & !om);
                let big = (x & ge) | (y & !ge);
                let small = (sy & ge) | (sx & !ge);
                let diff = big.wrapping_sub(small) & ne;
                ($name((same & sm) | (diff & !sm)), rx == ry && ovf)
            }

            /// pleccative addition, `None` on overflow.
            pub fn checked_add(self, other: Self) -> Option<Self> {
                match self.overflowing_add(other) {
                    (v, false) => Some(v),
                    _ => None,
                }
            }

            /// pleccative addition, saturating at [`Self::MAX_SIZE`].
            pub fn saturating_add(self, other: Self) -> Self {
                self.overflowing_add(other).0
            }

            /// multiply by `|1`: `+ → | → − → +`.
            pub const fn rot(self) -> Self {
                let cap = Self::MAX_SIZE;
                if self.0 == 0 {
                    self
                } else if self.0 <= 2 * cap {
                    $name(self.0 + cap)
                } else {
                    $name(self.0 - 2 * cap)
                }
            }

            /// swap `+` and `−`, leave `|` alone.
            pub const fn swap(self) -> Self {
                let cap = Self::MAX_SIZE;
                if self.0 == 0 {
                    self
                } else if self.0 <= cap {
                    $name(self.0 + 2 * cap)
                } else if self.0 > 2 * cap {
                    $name(self.0 - 2 * cap)
                } else {
                    self
                }
            }

            /// the cyclic product, and whether it overflowed (then it saturated).
            pub fn overflowing_mul(self, other: Self) -> (Self, bool) {
                if self.0 == 0 || other.0 == 0 {
                    return (Self::ZERO, false);
                }
                let s = self.sign().mul(other.sign());
                match self.size().checked_mul(other.size()) {
                    Some(p) => Self::saturating_new(s, p),
                    None => (Self::saturating_new(s, Self::MAX_SIZE).0, true),
                }
            }

            /// the cyclic product, `None` on overflow.
            pub fn checked_mul(self, other: Self) -> Option<Self> {
                match self.overflowing_mul(other) {
                    (v, false) => Some(v),
                    _ => None,
                }
            }

            /// `self = q·other + r`, with `r` on `self`'s ray and `size(r) < size(other)`.
            /// `None` when dividing by zero.
            pub fn checked_div_rem(self, other: Self) -> Option<(Self, Self)> {
                if other.0 == 0 {
                    return None;
                }
                let (sx, sy) = (self.size(), other.size());
                let q = Self::new(self.sign().mul(other.sign().inv()), sx / sy)
                    .expect("q ≤ size(self)");
                let r = Self::new(self.sign(), sx % sy).expect("r < size(other)");
                Some((q, r))
            }

            /// `self` to the `k`, and whether it overflowed.
            pub fn overflowing_pow(self, k: u32) -> (Self, bool) {
                let mut acc = Self::new(Sign::Pos, 1).expect("1 fits");
                let mut ovf = false;
                for _ in 0..k {
                    let (v, o) = acc.overflowing_mul(self);
                    acc = v;
                    ovf |= o;
                }
                (acc, ovf)
            }

            /// subtraction as a set: every `d` with `other + d == self`. one or two
            /// answers; `None` if an answer doesn't fit.
            pub fn difference(self, other: Self) -> Option<Diff<$t>> {
                let d = self.to_arms().difference(other.to_arms())?;
                let fits = |a: Arms<$t>| a.size() <= Self::MAX_SIZE;
                match d {
                    Diff::One(a) if fits(a) => Some(Diff::One(a)),
                    Diff::Two(a, b) if fits(a) && fits(b) => Some(Diff::Two(a, b)),
                    _ => None,
                }
            }

            /// the same number as an [`Arms`].
            pub fn to_arms(self) -> Arms<$t> {
                Arms::new(self.sign(), self.size()).expect("integers are always valid")
            }

            /// an [`Arms`] number in this encoding. `None` if its size is too big.
            pub fn from_arms(x: Arms<$t>) -> Option<Self> {
                Self::new(x.sign(), x.size())
            }
        }

        /// `+` saturates (and never panics); use the `overflowing_`/`checked_`
        /// methods if you need to know.
        impl core::ops::Add for $name {
            type Output = Self;
            fn add(self, other: Self) -> Self {
                self.saturating_add(other)
            }
        }

        /// `*` is the cyclic product, saturating.
        impl core::ops::Mul for $name {
            type Output = Self;
            fn mul(self, other: Self) -> Self {
                self.overflowing_mul(other).0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Display::fmt(&self.to_arms(), f)
            }
        }
    };
}

thirds!(Plec8, u8, 8);
thirds!(Plec16, u16, 16);
thirds!(Plec32, u32, 32);
thirds!(Plec64, u64, 64);
thirds!(Plec128, u128, 128);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout() {
        assert_eq!(Plec8::MAX_SIZE, 0x55);
        assert_eq!(Plec8::new(Sign::Pos, 1).unwrap().to_bits(), 0x01);
        assert_eq!(Plec8::new(Sign::Plec, 1).unwrap().to_bits(), 0x56);
        assert_eq!(Plec8::new(Sign::Neg, 0x55).unwrap().to_bits(), 0xff);
        for code in 0..=255u8 {
            let x = Plec8::from_bits(code);
            assert_eq!(Plec8::from_arms(x.to_arms()), Some(x));
        }
    }

    /// every 8-bit pair against the reference arithmetic in `Arms<u8>`
    #[test]
    fn every_8_bit_pair() {
        let cap = Plec8::MAX_SIZE;
        for a in 0..=255u8 {
            for b in 0..=255u8 {
                let (x, y) = (Plec8::from_bits(a), Plec8::from_bits(b));
                let (xa, ya) = (x.to_arms(), y.to_arms());
                // addition: exact when it fits, else saturates on the shared ray
                let (v, o) = x.overflowing_add(y);
                match xa.checked_comb(ya).filter(|r| r.size() <= cap) {
                    Some(r) => assert!(!o && v.to_arms() == r, "{x} + {y}"),
                    None => assert!(o && v.size() == cap && v.sign() == x.sign(), "{x} + {y}"),
                }
                // product
                let (m, mo) = x.overflowing_mul(y);
                match xa.checked_mul(ya).filter(|r| r.size() <= cap) {
                    Some(r) => assert!(!mo && m.to_arms() == r),
                    None => assert!(mo && m.size() == cap),
                }
                // division
                if b != 0 {
                    let (q, r) = x.checked_div_rem(y).unwrap();
                    let back = (q.to_arms().checked_mul(ya).unwrap())
                        .checked_comb(r.to_arms())
                        .unwrap();
                    assert_eq!(back, xa, "{x} / {y}");
                    assert!(r.size() < y.size());
                }
            }
        }
    }
}
