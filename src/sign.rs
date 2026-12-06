//! the three signs.

use core::fmt;

/// one of the three rays.
///
/// the order `Pos, Plec, Neg` is the cyclic order: multiplying by `|1` turns
/// `+` into `|`, `|` into `−` and `−` into `+`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Sign {
    /// `+`
    Pos,
    /// `|`, the pleccative sign
    Plec,
    /// `−`
    Neg,
}

impl Sign {
    /// all three, in cyclic order.
    pub const ALL: [Sign; 3] = [Sign::Pos, Sign::Plec, Sign::Neg];

    /// position in the cyclic order: `+` is 0, `|` is 1, `−` is 2.
    pub const fn index(self) -> u8 {
        match self {
            Sign::Pos => 0,
            Sign::Plec => 1,
            Sign::Neg => 2,
        }
    }

    /// the sign at a position in the cyclic order (taken mod 3).
    pub const fn from_index(i: u8) -> Sign {
        match i % 3 {
            0 => Sign::Pos,
            1 => Sign::Plec,
            _ => Sign::Neg,
        }
    }

    /// the cyclic product: `|·| = −`, `|·− = +`, `−·− = |`, and `+` is 1.
    /// this is the only sign multiplication with `+` as 1 that distributes over
    /// pleccative addition.
    pub const fn mul(self, other: Sign) -> Sign {
        Sign::from_index(self.index() + other.index())
    }

    /// the inverse for the cyclic product: `|` and `−` swap.
    pub const fn inv(self) -> Sign {
        Sign::from_index(3 - self.index())
    }

    /// multiply by `|1`: `+ → | → − → +`.
    pub const fn rot(self) -> Sign {
        Sign::from_index(self.index() + 1)
    }

    /// the sign that is neither `self` nor `other`. `None` if they're equal.
    pub const fn third(self, other: Sign) -> Option<Sign> {
        if self.index() == other.index() {
            None
        } else {
            Some(Sign::from_index(3 - self.index() - other.index()))
        }
    }

    /// swap `+` and `−`, leave `|` alone. a symmetry of pleccative addition, but
    /// not of the cyclic product.
    pub const fn swap(self) -> Sign {
        match self {
            Sign::Pos => Sign::Neg,
            Sign::Neg => Sign::Pos,
            Sign::Plec => Sign::Plec,
        }
    }

    /// the symbol: `+`, `|` or `-`.
    pub const fn symbol(self) -> char {
        match self {
            Sign::Pos => '+',
            Sign::Plec => '|',
            Sign::Neg => '-',
        }
    }
}

impl fmt::Display for Sign {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.symbol())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cyclic_table() {
        use Sign::*;
        assert_eq!(Plec.mul(Plec), Neg);
        assert_eq!(Plec.mul(Neg), Pos);
        assert_eq!(Neg.mul(Neg), Plec);
        for s in Sign::ALL {
            assert_eq!(Pos.mul(s), s);
            assert_eq!(s.mul(s.inv()), Pos);
            assert_eq!(s.rot(), Plec.mul(s));
            assert_eq!(s.third(s), None);
            for t in Sign::ALL {
                assert_eq!(s.mul(t), t.mul(s));
                if s != t {
                    let u = s.third(t).unwrap();
                    assert!(u != s && u != t);
                }
            }
        }
    }
}
