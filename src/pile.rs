//! hyperaddition: put everything on a pile and ask what it can become.

use crate::arms::Arms;
use crate::sign::Sign;
use crate::size::Size;

/// a pile: one running total per ray.
///
/// adding to a pile is ordinary addition of totals, so it's associative and the
/// order never matters. the questions you ask at the end are:
///
/// * [`Pile::balance`]: the one fair single answer (it's unique, proved in lean)
/// * [`Pile::radius`]: the smallest total
/// * [`Pile::contains`]: can the pile be cancelled down to this number? the set of
///   such numbers (the hypersum) is the ball of radius `radius()` around `balance()`
///   in the tripod distance. with integer sizes, only the points at an even
///   distance from the edge count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pile<T: Size> {
    totals: [T; 3],
}

impl<T: Size> Default for Pile<T> {
    fn default() -> Self {
        Pile {
            totals: [T::ZERO; 3],
        }
    }
}

/// a pile total overflowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Overflow;

impl<T: Size> Pile<T> {
    /// an empty pile.
    pub fn new() -> Self {
        Self::default()
    }

    /// a pile with these totals (`+`, `|`, `−`). `None` for an invalid float.
    pub fn from_totals(pos: T, plec: T, neg: T) -> Option<Self> {
        (pos.is_valid() && plec.is_valid() && neg.is_valid()).then_some(Pile {
            totals: [pos, plec, neg],
        })
    }

    /// the total on one ray.
    pub fn total(&self, s: Sign) -> T {
        self.totals[s.index() as usize]
    }

    /// put a number on the pile.
    pub fn push(&mut self, x: Arms<T>) -> Result<(), Overflow> {
        if x.is_zero() {
            return Ok(());
        }
        let i = x.sign().index() as usize;
        self.totals[i] = self.totals[i].checked_add(x.size()).ok_or(Overflow)?;
        Ok(())
    }

    /// a pile from a list of numbers.
    pub fn of<I: IntoIterator<Item = Arms<T>>>(items: I) -> Result<Self, Overflow> {
        let mut p = Self::new();
        for x in items {
            p.push(x)?;
        }
        Ok(p)
    }

    /// the rays sorted by total, biggest first.
    fn ranked(&self) -> [Sign; 3] {
        let mut r = Sign::ALL;
        // three elements: a fixed little sorting network
        if self.total(r[1]) > self.total(r[0]) {
            r.swap(0, 1);
        }
        if self.total(r[2]) > self.total(r[1]) {
            r.swap(1, 2);
        }
        if self.total(r[1]) > self.total(r[0]) {
            r.swap(0, 1);
        }
        r
    }

    /// the smallest total: the amount that cancelled three ways, and the radius
    /// of the hypersum ball.
    pub fn radius(&self) -> T {
        self.total(self.ranked()[2])
    }

    /// Balance: knock the smallest total off all three, then add what's left.
    /// that's the biggest ray, by (biggest − middle).
    pub fn balance(&self) -> Arms<T> {
        let [l, m, _] = self.ranked();
        Arms::new(l, self.total(l).sub_le(self.total(m))).expect("valid by construction")
    }

    /// is `x` in the hypersum? that is: can the pile be cancelled down to exactly
    /// `x`? the triangle test: take `x` off its ray, and the three totals left must
    /// form a (possibly flat) triangle. with integer sizes the perimeter must also
    /// be even.
    pub fn contains(&self, x: Arms<T>) -> bool {
        let mut p = self.totals;
        if !x.is_zero() {
            let i = x.sign().index() as usize;
            if x.size() > p[i] {
                return false;
            }
            p[i] = p[i].sub_le(x.size());
        }
        let tri = |a: T, b: T, c: T| match b.checked_add(c) {
            Some(s) => a <= s,
            None => true,
        };
        if !(tri(p[0], p[1], p[2]) && tri(p[1], p[0], p[2]) && tri(p[2], p[0], p[1])) {
            return false;
        }
        if T::DISCRETE {
            // even perimeter: parity of p0 + p1 + p2 without overflowing
            let odd = [p[0], p[1], p[2]].iter().filter(|v| !v.is_even()).count();
            odd % 2 == 0
        } else {
            true
        }
    }

    /// can the whole pile vanish? (the totals form a triangle, with an even
    /// perimeter for integers.)
    pub fn can_vanish(&self) -> bool {
        self.contains(Arms::zero())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ball_example() {
        // +5, −4, |10: center |5, radius 4
        let p = Pile::of([Arms::<u32>::pos(5), Arms::neg(4), Arms::plec(10)]).unwrap();
        assert_eq!(p.balance(), Arms::plec(5));
        assert_eq!(p.radius(), 4);
        assert!(p.contains(Arms::plec(9)));
        assert!(p.contains(Arms::plec(1)));
        assert!(!p.contains(Arms::plec(6))); // wrong parity
        assert!(!p.contains(Arms::plec(11))); // outside
    }
}
