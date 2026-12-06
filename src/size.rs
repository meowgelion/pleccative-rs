//! what a size can be: an unsigned integer or an `f64`.

use core::fmt::{Debug, Display};

/// a size on a ray. implemented for `u8`, `u16`, `u32`, `u64`, `u128`, `usize` and `f64`.
///
/// integer sizes can overflow, so every operation that adds or multiplies sizes
/// has a checked version. `f64` sizes must be finite and `>= 0` (see [`Size::is_valid`]).
///
/// with `f64`, the arithmetic is float arithmetic. sizes the float format holds
/// exactly (like `k / 1024`) behave exactly like the math. otherwise ordinary
/// rounding applies, so `(x + y) + z` can differ from `x + (y + z)` by rounding even
/// when the math says they're equal.
pub trait Size: Copy + PartialEq + PartialOrd + Debug + Display + 'static {
    /// zero.
    const ZERO: Self;
    /// one.
    const ONE: Self;
    /// true for integer sizes. with whole numbers, hypersums carry a parity
    /// condition (you can't cancel half a unit).
    const DISCRETE: bool;

    /// `self + other`, or `None` on overflow.
    fn checked_add(self, other: Self) -> Option<Self>;
    /// `self - other`. only called with `self >= other`.
    fn sub_le(self, other: Self) -> Self;
    /// `self * other`, or `None` on overflow.
    fn checked_mul(self, other: Self) -> Option<Self>;
    /// the largest value, used when saturating.
    fn max_value() -> Self;
    /// is this a usable size? integers always are; floats must be finite and `>= 0`.
    fn is_valid(self) -> bool;
    /// is this even? floats: always true (any real can be halved).
    fn is_even(self) -> bool;

    /// the smaller of two sizes.
    fn min2(self, other: Self) -> Self {
        if other < self {
            other
        } else {
            self
        }
    }
    /// the larger of two sizes.
    fn max2(self, other: Self) -> Self {
        if other > self {
            other
        } else {
            self
        }
    }
}

macro_rules! int_size {
    ($($t:ty),*) => {$(
        impl Size for $t {
            const ZERO: Self = 0;
            const ONE: Self = 1;
            const DISCRETE: bool = true;
            fn checked_add(self, other: Self) -> Option<Self> { <$t>::checked_add(self, other) }
            fn sub_le(self, other: Self) -> Self { self - other }
            fn checked_mul(self, other: Self) -> Option<Self> { <$t>::checked_mul(self, other) }
            fn max_value() -> Self { <$t>::MAX }
            fn is_valid(self) -> bool { true }
            fn is_even(self) -> bool { self % 2 == 0 }
        }
    )*};
}
int_size!(u8, u16, u32, u64, u128, usize);

impl Size for f64 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const DISCRETE: bool = false;
    fn checked_add(self, other: Self) -> Option<Self> {
        let s = self + other;
        s.is_finite().then_some(s)
    }
    fn sub_le(self, other: Self) -> Self {
        self - other
    }
    fn checked_mul(self, other: Self) -> Option<Self> {
        let p = self * other;
        p.is_finite().then_some(p)
    }
    fn max_value() -> Self {
        f64::MAX
    }
    fn is_valid(self) -> bool {
        self.is_finite() && self >= 0.0
    }
    fn is_even(self) -> bool {
        true
    }
}
