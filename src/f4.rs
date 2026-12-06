//! F₄, the field with four elements: 0 and the three signs.
//!
//! `s + s = 0`, two different signs add to the third, and signs multiply cyclically
//! (`+` is 1, `|` is w, `−` is w²). it's the sign level of model K.

use crate::sign::Sign;

/// an element of F₄.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum F4 {
    /// 0
    Zero,
    /// a sign: `+` = 1, `|` = w, `−` = w²
    S(Sign),
}

impl F4 {
    /// all four elements.
    pub const ALL: [F4; 4] = [
        F4::Zero,
        F4::S(Sign::Pos),
        F4::S(Sign::Plec),
        F4::S(Sign::Neg),
    ];
    /// 1
    pub const ONE: F4 = F4::S(Sign::Pos);
}

impl core::ops::Add for F4 {
    type Output = F4;
    fn add(self, other: F4) -> F4 {
        match (self, other) {
            (F4::Zero, y) => y,
            (x, F4::Zero) => x,
            (F4::S(s), F4::S(t)) => match s.third(t) {
                None => F4::Zero,
                Some(u) => F4::S(u),
            },
        }
    }
}

impl core::ops::Mul for F4 {
    type Output = F4;
    fn mul(self, other: F4) -> F4 {
        match (self, other) {
            (F4::S(s), F4::S(t)) => F4::S(s.mul(t)),
            _ => F4::Zero,
        }
    }
}

/// evaluate a polynomial over F₄ (constant term first).
pub fn eval(coeffs: &[F4], x: F4) -> F4 {
    coeffs.iter().rev().fold(F4::Zero, |acc, &c| acc * x + c)
}

/// how many times `r` is a root of the polynomial (constant term first), by
/// repeated synthetic division. the zero polynomial gives `usize::MAX`.
pub fn root_multiplicity(coeffs: &[F4], r: F4) -> usize {
    let mut f: Vec<F4> = coeffs.to_vec();
    while f.last() == Some(&F4::Zero) {
        f.pop();
    }
    if f.is_empty() {
        return usize::MAX;
    }
    let mut m = 0;
    while f.len() > 1 && eval(&f, r) == F4::Zero {
        // divide by (x − r) = (x + r) in characteristic 2
        let n = f.len() - 1;
        let mut q = vec![F4::Zero; n];
        let mut carry = F4::Zero;
        for i in (1..=n).rev() {
            carry = f[i] + carry * r;
            q[i - 1] = carry;
        }
        f = q;
        m += 1;
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_laws() {
        for a in F4::ALL {
            assert_eq!(a + a, F4::Zero);
            assert_eq!(F4::ONE * a, a);
            if a != F4::Zero {
                assert!(F4::ALL.iter().any(|&b| a * b == F4::ONE));
            }
            for b in F4::ALL {
                for c in F4::ALL {
                    assert_eq!((a + b) + c, a + (b + c));
                    assert_eq!(a * (b + c), a * b + a * c);
                }
            }
        }
    }

    #[test]
    fn x_cubed_plus_one_splits() {
        let f = [F4::ONE, F4::Zero, F4::Zero, F4::ONE];
        for s in Sign::ALL {
            assert_eq!(root_multiplicity(&f, F4::S(s)), 1);
        }
        // (x + 1)^3 = x^3 + x^2 + x + 1
        assert_eq!(root_multiplicity(&[F4::ONE; 4], F4::ONE), 3);
    }
}
