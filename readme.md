# pleccative

numbers with a third sign, in rust.

besides `+` and `−` there's `|`, read "pleccative". picture three rays glued at one zero. same sign: add the sizes. different signs: the bigger size wins by the difference, and a tie is 0.

```rust
use pleccative::Arms;

let (p, q, n) = (Arms::<u32>::pos, Arms::<u32>::plec, Arms::<u32>::neg);
assert_eq!(q(5) + p(4), q(1));
assert_eq!(q(4) + n(4), Arms::zero());

// brackets matter once all three rays show up
assert_eq!((q(5) + p(4)) + n(4), n(3));
assert_eq!(q(5) + (p(4) + n(4)), q(5));
assert!(!Arms::associates(q(5), p(4), n(4)));
```

the math behind this (proved in lean 4, with the research notes) lives in [pleccatives](https://github.com/meowgelion/pleccatives). this crate is the usable version.

## what's in it

| module | what it does |
|---|---|
| `Arms<T>` | the numbers, with sizes in `u8`…`u128`, `usize` or `f64`. `+` is pleccative addition, `*` is the cyclic product (`\|·\| = −`). checked and saturating versions of both, the associator theorem as `Arms::associates`, the two opposites of a number (`cancellers`), subtraction as a set (`difference`: `\|1 − \|2` is `+1` or `−1`), the tripod distance, parsing (`"\|7".parse()`) and printing |
| `Frac`, `/`, powers, roots | exact fraction sizes (`Frac`, parses `3/2` and `1.25`). with `Frac` or `f64` sizes you get `/`, `recip` (`1/\|2 = −½`), `checked_powi` (negative powers), `roots(n)` (`√(−4) = \|2`; cube roots come in threes for positives and not at all otherwise) and `checked_pow_ratio(p, q)` |
| `Pile<T>` | hyperaddition. throw numbers on a pile in any order, then ask for `balance()` (the one fair answer), `radius()`, or `contains(x)` (can the pile cancel down to `x`?). the set of reachable answers is a ball |
| `thirds` | `Plec8` … `Plec128`: a pleccative number in 8 to 128 bits with no wasted codes. every bit pattern is a valid number, there's one zero, all three rays get the same range. `overflowing_add`, `checked_add`, `saturating_add`, the same for `mul`, `checked_div_rem`, `rot`, `swap` |
| `hyperfield` | the axiom list of a *pleccative hyperfield*, `check_axioms` to test any finite structure against it, and the examples F₄ and V |
| `k` | model K, a pleccative hyperfield with sizes: set-valued sums with a closed form, and polynomials over it (`KPoly`: roots, multiplicities, `roots()` for `f64` sizes) |
| `tropical` | tropical pleccatives: associative, and `+1` keeps both of its opposites |
| `all_bracketings` | every value any bracketing of a short list can give |

## a few things worth knowing

- **`+` on `Arms` isn't associative.** that's the point, and it's exactly characterized: brackets matter iff three nonzero numbers sit on three different rays and the middle size is smaller than the outer two combined. use `Pile` when you don't want order to matter.
- **nothing fails silently.** `Arms` `+` and `*` panic on overflow, like integer `+` in a debug build. use `checked_comb`, `saturating_comb` and `checked_mul` to avoid that. the `thirds` types saturate and report it, `overflowing_*` style.
- **with `f64` sizes it's float arithmetic.** sizes the float format holds exactly (like `k / 1024`) behave exactly like the math. otherwise ordinary rounding applies.
- **speed.** thirds addition is branch-free. element-wise it ran at about 2× a plain `u64` add in the `bits` example on the machine this was written on. a long fold is slower relative to integers, because integer sums can be reordered and vectorized and pleccative ones can't. `cargo run --release --example bits` measures it on yours.

## examples

```
cargo run --example basics      # the rules, brackets, opposites, subtraction, products
cargo run --example hypersum    # piles, Balance, the ball
cargo run --example algebra     # hyperfields, K, tropical, roots of x³ + 1
cargo run --example fractions   # reciprocals, fractions, powers and roots, exactly
cargo run --release --example bits
```

## how it's tested

- the `thirds` port is checked against 20 000 vectors produced by pleccatives' `plec.h` at 8, 16, 32, 64 and 128 bits (add, mul, divmod, subtraction, rot, swap, overflow flags), and against the reference arithmetic on every 8-bit pair. every 16-bit pair, 4.3 billion of them, is behind `cargo test --release --test exhaustive -- --ignored`.
- the theorems are checked by brute force on this crate's own code: the associator theorem on every triple up to size 8, the ball against solving the cancellation equations, bracketings filling the ball, three numbers landing on its edge, K and tropical associativity on grids, the axiom checker on F₄ and V, and on a broken structure it has to reject.
- reciprocals, division, powers, roots and fractional powers are checked against 4 800 vectors from pleccatives' python (exact fractions), and the fraction laws (`a/b ⊙ c/d = (ad ⊙ bc)/(bd)`, `a/b = c/d` iff `ad = bc`) on every small case.
- K's polynomial root multiplicities are checked against 761 cases that pleccatives' python computed from the baker–lorscheid definition by searching every quotient.
- tests were run with deliberately broken code (an off-by-one in the associator test, in the overflow check) to make sure they fail.

```
cargo test
cargo test --release --test exhaustive -- --ignored
```
