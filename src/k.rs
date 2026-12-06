//! model K: a pleccative hyperfield with sizes, and polynomials over it.
//!
//! elements are ordinary [`Arms`] numbers. K's addition returns a set:
//!
//! * unequal sizes: the bigger one wins
//! * equal sizes, different rays: the third ray, at that size
//! * equal sizes, same ray: 0 or anything strictly smaller, on any ray
//!
//! and multiplication is the cyclic product ([`Arms::checked_mul`]). with real
//! sizes (`f64`) K is a pleccative hyperfield. it's associative for every size,
//! proved in lean (`pleccative_real.k_field`). here `−x = x`: every element is its
//! own negative.
//!
//! a sum of any number of terms has a closed form ([`sum`]): take the biggest size
//! M, add up in F₄ the signs that reach M. a sign gives that sign at M; zero gives
//! everything smaller than M.

use crate::arms::Arms;
use crate::f4::{self, F4};
use crate::size::Size;

/// a set of K elements, as produced by K's addition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KSet<T: Size> {
    /// exactly one element.
    One(Arms<T>),
    /// 0 and everything with size strictly less than this (which is > 0).
    Below(T),
}

impl<T: Size> KSet<T> {
    /// is `t` in the set?
    pub fn contains(&self, t: Arms<T>) -> bool {
        match *self {
            KSet::One(x) => x == t,
            KSet::Below(m) => t.size() < m,
        }
    }
}

/// every value of `x ⊞ y` in K.
pub fn add<T: Size>(x: Arms<T>, y: Arms<T>) -> KSet<T> {
    sum([x, y])
}

/// every value of `x₁ ⊞ x₂ ⊞ … ⊞ xₙ` in K (any bracketing gives the same set).
pub fn sum<T: Size, I: IntoIterator<Item = Arms<T>>>(items: I) -> KSet<T> {
    let mut m = T::ZERO;
    let mut sigma = F4::Zero;
    for x in items {
        if x.size() > m {
            m = x.size();
            sigma = F4::S(x.sign());
        } else if x.size() == m && !x.is_zero() {
            sigma = sigma + F4::S(x.sign());
        }
    }
    if m == T::ZERO {
        return KSet::One(Arms::zero());
    }
    match sigma {
        F4::S(s) => KSet::One(Arms::new(s, m).expect("valid")),
        F4::Zero => KSet::Below(m),
    }
}

/// a polynomial over K, constant term first.
#[derive(Clone, Debug, PartialEq)]
pub struct KPoly<T: Size> {
    /// the coefficients `c₀, c₁, …, cₙ`.
    pub coeffs: Vec<Arms<T>>,
}

impl<T: Size> KPoly<T> {
    /// a polynomial from its coefficients, constant term first.
    pub fn new(coeffs: Vec<Arms<T>>) -> Self {
        KPoly { coeffs }
    }

    /// the terms `cᵢ·aⁱ`. `None` on overflow.
    pub fn terms(&self, a: Arms<T>) -> Option<Vec<Arms<T>>> {
        let mut pow = Arms::new(crate::Sign::Pos, T::ONE).expect("1 is valid");
        let mut out = Vec::with_capacity(self.coeffs.len());
        for (i, &c) in self.coeffs.iter().enumerate() {
            if i > 0 {
                pow = pow.checked_mul(a)?;
            }
            out.push(c.checked_mul(pow)?);
        }
        Some(out)
    }

    /// the set `p(a)`. `None` on overflow.
    pub fn value(&self, a: Arms<T>) -> Option<KSet<T>> {
        Some(sum(self.terms(a)?))
    }

    /// is `a` a root, i.e. is 0 in `p(a)`? exactly when the biggest terms' signs
    /// cancel in F₄ (proved in lean: `pleccative_real.root_iff`). `None` on overflow.
    pub fn is_root(&self, a: Arms<T>) -> Option<bool> {
        Some(self.value(a)?.contains(Arms::zero()))
    }

    /// the initial form at `a`: the polynomial over F₄ made of the coefficients'
    /// signs, keeping only the terms that are biggest at `a`. `None` on overflow.
    pub fn initial_form(&self, a: Arms<T>) -> Option<Vec<F4>> {
        let terms = self.terms(a)?;
        let top = terms.iter().fold(T::ZERO, |m, t| m.max2(t.size()));
        Some(
            self.coeffs
                .iter()
                .zip(&terms)
                .map(|(c, t)| {
                    if !t.is_zero() && t.size() == top {
                        F4::S(c.sign())
                    } else {
                        F4::Zero
                    }
                })
                .collect(),
        )
    }

    /// the root multiplicity of a nonzero `a`, baker–lorscheid style: the
    /// multiplicity of `a`'s sign as a root of the initial form over F₄. that this
    /// equals the baker–lorscheid recursion is gunn's theorem for tropical
    /// extensions; c-pleccatives checks it against the recursion on 761 roots.
    /// for `a = 0` it's the number of leading zero coefficients.
    pub fn multiplicity(&self, a: Arms<T>) -> Option<usize> {
        if a.is_zero() {
            return Some(self.coeffs.iter().take_while(|c| c.is_zero()).count());
        }
        if !self.is_root(a)? {
            return Some(0);
        }
        let f = self.initial_form(a)?;
        Some(f4::root_multiplicity(&f, F4::S(a.sign())))
    }
}

impl KPoly<f64> {
    /// every root (with multiplicity) of a polynomial with `f64` sizes.
    ///
    /// root sizes are where the biggest term is reached at least twice (the
    /// newton polygon), so the candidates are `(|cᵢ| / |cⱼ|)^(1/(j−i))`. at each
    /// candidate size, the three signs are tested. float sizes are compared with a
    /// relative tolerance of `1e-9`, so this is for exploring, not for proofs.
    pub fn roots(&self) -> Vec<(Arms<f64>, usize)> {
        let mut out = Vec::new();
        let z = self.coeffs.iter().take_while(|c| c.is_zero()).count();
        if z > 0 && z < self.coeffs.len() {
            out.push((Arms::zero(), z));
        }
        let nz: Vec<(usize, f64)> = self
            .coeffs
            .iter()
            .enumerate()
            .filter(|(_, c)| !c.is_zero())
            .map(|(i, c)| (i, c.size()))
            .collect();
        let mut sizes: Vec<f64> = Vec::new();
        for (a, &(i, ci)) in nz.iter().enumerate() {
            for &(j, cj) in &nz[a + 1..] {
                let r = (ci / cj).powf(1.0 / (j - i) as f64);
                if r.is_finite() && r > 0.0 && !sizes.iter().any(|&s| (s - r).abs() <= 1e-9 * r) {
                    sizes.push(r);
                }
            }
        }
        sizes.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
        for r in sizes {
            // the top terms at this size, with tolerance
            let logs: Vec<(usize, f64)> = nz
                .iter()
                .map(|&(i, c)| (i, c.ln() + i as f64 * r.ln()))
                .collect();
            let top = logs
                .iter()
                .map(|&(_, l)| l)
                .fold(f64::NEG_INFINITY, f64::max);
            let tops: Vec<usize> = logs
                .iter()
                .filter(|&&(_, l)| (top - l) <= 1e-9 * top.abs().max(1.0))
                .map(|&(i, _)| i)
                .collect();
            if tops.len() < 2 {
                continue;
            }
            let mut f = vec![F4::Zero; self.coeffs.len()];
            for &i in &tops {
                f[i] = F4::S(self.coeffs[i].sign());
            }
            for s in crate::Sign::ALL {
                let m = f4::root_multiplicity(&f, F4::S(s));
                if m > 0 {
                    out.push((Arms::new(s, r).expect("positive"), m));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Sign;

    #[test]
    fn k_addition() {
        let p = Arms::<u32>::pos;
        let q = Arms::<u32>::plec;
        assert_eq!(add(p(3), q(2)), KSet::One(p(3)));
        assert_eq!(add(p(2), q(2)), KSet::One(Arms::neg(2)));
        assert_eq!(add(p(2), p(2)), KSet::Below(2));
        assert!(add(p(2), p(2)).contains(Arms::zero()));
        // +1 doesn't cancel |1 (the turn never cancels 1)
        assert!(!add(p(1), q(1)).contains(Arms::zero()));
    }

    #[test]
    fn cube_roots_of_one() {
        let one = Arms::<f64>::pos(1.0);
        let poly = KPoly::new(vec![one, Arms::zero(), Arms::zero(), one]);
        for s in Sign::ALL {
            assert_eq!(poly.is_root(Arms::new(s, 1.0).unwrap()), Some(true));
            assert_eq!(poly.multiplicity(Arms::new(s, 1.0).unwrap()), Some(1));
            assert_eq!(poly.is_root(Arms::new(s, 2.0).unwrap()), Some(false));
        }
        let roots = poly.roots();
        assert_eq!(roots.len(), 3);
        assert!(roots
            .iter()
            .all(|(r, m)| (r.size() - 1.0).abs() < 1e-12 && *m == 1));
    }
}
