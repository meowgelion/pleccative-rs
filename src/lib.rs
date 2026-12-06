//! # pleccative
//!
//! numbers with a third sign. besides `+` and `−` there's `|`, "pleccative". picture
//! three rays glued at one zero. same sign: add the sizes. different signs: the
//! bigger size wins by the difference, and a tie is 0.
//!
//! ```
//! use pleccative::Arms;
//!
//! let (p, q, n) = (Arms::<u32>::pos, Arms::<u32>::plec, Arms::<u32>::neg);
//! assert_eq!(q(5) + p(4), q(1));
//! assert_eq!(q(4) + n(4), Arms::zero());
//!
//! // brackets matter once all three rays show up
//! assert_eq!((q(5) + p(4)) + n(4), n(3));
//! assert_eq!(q(5) + (p(4) + n(4)), q(5));
//! assert!(!Arms::associates(q(5), p(4), n(4)));
//! ```
//!
//! what's here:
//!
//! * [`Arms`]: the numbers, with `+` (pleccative addition), `*` (the cyclic product),
//!   set-valued subtraction, and the associator theorem as a function
//! * [`powers`]: with `f64` or exact [`Frac`] sizes, `/`, reciprocals, negative and
//!   fractional powers, and roots (`√(−4) = |2`; cube roots come in threes or not at all)
//! * [`Pile`]: hyperaddition. add numbers in any order and ask what the pile can
//!   become: a ball around [`Pile::balance`]
//! * [`thirds`]: the bit encoding, 8 to 128 bits, no wasted codes, about as fast as
//!   integer addition
//! * [`hyperfield`]: the axiom list of a pleccative hyperfield, an exhaustive checker,
//!   and the finite examples F₄ and V
//! * [`k`] and [`tropical`]: two infinite structures where addition *is* associative
//!   (it returns a set), and polynomial roots over K
//!
//! the math is from the pleccatives repo, where it's proved in lean 4. this crate
//! is tested against that repo's c library and python research code.

#![warn(missing_docs)]

pub mod arms;
pub mod f4;
pub mod frac;
pub mod hyperfield;
pub mod k;
pub mod pile;
pub mod powers;
pub mod sign;
pub mod size;
pub mod thirds;
pub mod tropical;

pub use arms::{all_bracketings, Arms, Diff};
pub use frac::{DivSize, Frac};
pub use pile::Pile;
pub use sign::Sign;
pub use size::Size;
pub use thirds::{Plec128, Plec16, Plec32, Plec64, Plec8};
