one-exact-dyadic: two stop-and-ask points from the survey. I'm building the dyadic type meanwhile; nothing is pushed yet beyond your c5520b41bc.

A. THE ORIENTATION DOOR NEEDS TWO PUBLIC SHAPES. You asked me to name them rather than pick.
- Shape 1, on f64 points: `orient3d(a, b, c, d: [f64; 3]) -> Ordering`, and `line_side(dir, o, p, q)` on f64.
  - It filters with Shewchuk's static bound, then Expansion where Expansion's precondition holds, then the dyadic type where it does not (subnormal or overflowing products).
  - It is total.
  - Readers: mesh's `orient` on corners, `geom_core::exact::line_side`, and topo quad_lane's `triple_product` sum.
- Shape 2, on built rational points: the predicate generic over a ring, `det3<R: ExactRing>(a, b, c: &[R; 3]) -> R`.
  - geom-core would own the trait (today mesh's private `Ring`), with two instances: the interval filter (DInterval, enclosed) and the dyadic type.
  - A sign is decided on the interval, and on the dyadic only where the interval holds zero.
  - Readers: mesh's `line_side`, `orient2_built` and the other built-point predicates. Mesh's `HPoint`s are num/den pairs of exact values.
- Why one shape cannot hold both: a door taking only `[Dyadic; 3]` would make mesh build BigInts on every predicate it now decides on the interval. Its fans, books and spheres would be several times slower, well past your 10% line.
- My recommendation: both shapes, in one geom-core module.
  - Shape 1 is Shape 2 specialised to f64 inputs, with Expansion as its middle tier.
  - That puts the ring trait in geom-core's public surface. Mesh's other ~25 predicates keep their bodies and read the trait from there.
  - The alternative is Shape 1 only, with mesh keeping its generic predicates over the geom-core type and a geom-core trait. That leaves mesh with no orientation door, which the brief's item 2 asks for.
- A side effect of Shape 1: `geom_core::exact::line_side` returns `None` today where a product overflows. With the dyadic fallback it would return a sign there instead. The only shipped reader is editor-core pick (`resolve/pick.rs`, `line_side(...).map(...)`), so the change is observable only past f64's range. Keep `None` there (the door answers Option), or let it decide? I'd keep `None` for this unit, so that nothing observable moves.

B. COPIES THE ITEM MISSED. I swept for `>> 52` / `0x7ff` decodes of an f64 into an integer mantissa. Beyond the item's list:
- Shipped:
  - `geom-core/src/sym/rational.rs` `Rat::of_f64`: i128 mantissa; `None` and a Ring refusal on non-finite.
  - `geom-core/src/exact.rs` `low_bit`: a mantissa's trailing zeros; `None` on zero or non-finite.
  - `geom-core/src/spline/weight_scale.rs` `exponent`.
  - `geom-brep/src/polygon_orientation.rs` `exponent`, via `libm::frexp`.
  - `quantity/src/units.rs` `over`. quantity is a leaf below geom-core and cannot read it, so that one stays, with the reason stated.
  - `step-import/src/recognize.rs` `in_range`: an exponent range check, not a decode; not this class.
- Test-only, BigInt or i128 dyadic or rational decodes:
  - topo: `census/segment_fuzz.rs` `big`, `link/cone_fuzz.rs` `of`, `tests/the_fin_crown_winds_as_a_solid.rs` `exact`;
  - mesh: `cert.rs` tests `exact_difference`;
  - bvh: `tests/ray.rs` `of`. bvh's dependencies need checking;
  - geom-core: `spline/blossom.rs` tests, `tests/interval_exact_fuzz.rs`, `tests/review_m5_pr2_scratch{,_hull}.rs`, `tests/certification_door_differential.rs`, `tests/exact_q/mod.rs` (a rational type);
  - geom-brep: `implicit.rs` tests (a second Dyadic), `polygon_orientation_rows.rs` `parts`, `exact_q.rs` `Q::of` (a rational type);
  - geom: `curves/conic/polynomial_rows.rs` `q`, `cover/tests/gauge_rows.rs`;
  - `interval-transcendentals/tests/review_fuzz_exact.rs`. That is a separate root below geom-core, so it cannot read it.
- That is about 20 more sites, against the item's 6. My plan:
  - every BigInt dyadic decode, and every rational's f64 decode, in a crate that can depend on geom-core, reads the one decode;
  - i128/u128 decodes in review-probe files are independent oracles of the code under test, so they stay, each with its reason;
  - interval-transcendentals and quantity stay, below geom-core.
- Tell me if you want a narrower unit: the item's six plus the shipped ones, with the rest filed.

C. BEHAVIOURAL DIFFERENCES BETWEEN COPIES (only where a value could differ):
- Non-finite input. mesh `arith`, geom-brep `exact_dyadic` and `exact_q`, and topo `props` decode NaN or infinity silently as a finite garbage value. geom-core `test_support` and topo `quad_lane` assert. `Rat::of_f64` and `low_bit` return `None`.
  - The one type will refuse loudly: `of` panics, and a `try_of` returns `Option` for `Rat` and `low_bit`. No current caller passes a non-finite value; mesh refuses NotFinite before decoding.
- −0.0. The mantissa is 0 everywhere; the exponent is 0 in some copies and −1074 in others. The value is the same.
- geom-brep `Dy::to_f64` is not a bound. It truncates to the top 64 bits and clamps the exponent at −1070, so it is wrong in the subnormals. Its one reader, `implicit.rs` `gap`, documents "rounded up" and multiplies by (1 + 1e-12).
  - The one type has outward `bounds`, so `gap` would read the upper end, which is a true upper bound.
  - That moves a test-internal number by under 1e-12 relative, and no caller's result.
  - This is a finding: `gap`'s doc is false today. Unless you say otherwise I fix it with the move and name it in the report.
- mesh `arith::pow2(k: i64)` against `geom_core::pow2(e: i32)`: equal on f64's range. mesh's shifts out of range, but no caller calls it there. It folds into `geom_core::pow2`.
- d9 goldens before any change: the same five tilted digests as on PR 9299, recorded.
