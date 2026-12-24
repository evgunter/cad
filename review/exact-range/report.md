# Review: `belly-past-the-exact-range`

Frozen head `561c72127e84fc153678d12f9aab3880ab9c45fe`, against
`179116d2c966ba482dc437d3465b204d1c83856c`. The checkout was at that head.

## Verdict: APPROVE-WITH-FIXES

No MAJOR. The code computes what it says, and the defect is cured wherever
I looked. The fixes are to tests, sentences and one tracker row.

Counts: 0 MAJOR, 5 MINOR, 5 NOTE, 8 style findings.

## Findings

**MINOR-1. The fallback's own formulas are mostly unguarded.**
`crates/geom-core/src/exact.rs`, `harmonic_belly_past` and
`quartic_sign_algebra_past`. DEMONSTRATED, sure. Of 18 mutants, each run
against the unit's rows and every belly, quartic and `exact::tests` row
(28 tests), 8 stay green:

- `B` replaced by zero in `harmonic_belly_past`, and `B` read with the
  other semi-axis;
- the `c₀·A` term dropped, and the `s₀·B` term dropped;
- the signs of `144pq̂²s` and of `4p³q̂²` turned (the brief's "one term of
  `Δ`": the other four go red);
- the overflow exit of `f64::harmonic_belly` back to NaN;
- the zero-denominator exit answering poison.

The rows reach the fallback only through a tiny input, and every term that
the tiny input multiplies is then negligible. My oracle finds the shipped
formulas right, so this is a gap in the guard and not a wrong value. The
two rows under "Rows to lift" turn all 8 red. A ninth, the quotient's upper
bound taken for its lower, also stays green, and is equivalent: it is
within the bound that is promised.

**MINOR-2. A comment asserts what the test does not.**
`exact.rs`, `a_prefix_below_the_least_subnormal_is_not_kept`: "`D = 64²` to
its last bit, and `Δ` its leading `256·64³`". Only `D` is asserted. `Δ`,
which the replaced line did assert (as NaN), is now read by nothing in this
row. Sure (read).

**MINOR-3. The filed `Interval` row names the wrong cause, and its cure
helps no turned frame.**
`work/oneround/past-the-exact-range-an-interval-belly-…md`. DEMONSTRATED,
sure for the belly. Its title says that a conic turned four times can
refuse because it leaves the exact range. Lifted by `included::<Interval>()`,
a unit circle grazing a plane 1e-7 deep reads the exact enclosure at rest
(width 6.6e-23), and after ONE quarter turn, well inside the range, it
already reads the plain one (width 2.2e-16; 3.3e-15 after four). The cause
is that the turned frame's enclosure is no stated point, which is
`work/germ/a-lifted-frames-interval-belly-reads-the-plain-enclosure.md`.
The row's last sentence concedes this, and so contradicts its title. What
is left, stated points past the range, I found no producer of. P2 looks
too high for that.

**MINOR-4. Three sentences on when it is poison are not quite true.** Sure.

- `Real::quartic_sign_algebra`: "poison only where a coefficient is not
  finite or it overflows", "it" being each part. `f64` answers NaN for both
  where only one overflows: `(1, 1e80, 1)` gives `[NaN, NaN]`, though
  `D = 48`. The base did the same, and nothing is decided wrongly.
- `quartic.rs`, "Read exactly, the count … is the coefficients' own; where
  one overflows `Δ` is poison": "one" can only be a coefficient, and it is
  `Δ` (or `D`) that overflows. `(1, 1e80, 1)` has three finite coefficients.
- `Real::harmonic_belly` now gives "within `7u` of itself" with no
  exception below the normal range, where it does not hold (C1).

**MINOR-5. The oracle is no longer independent of what it judges.**
`crates/geom-core/src/test_support.rs`, `stored_belly`. Sure (read). Its
doc rests its worth on being `Dyadic` and "not the expansions" that
production sums. Production now sums the same terms at `Dyadic`, through
the same `dot`, so a defect in `Dyadic::plus` or `times` is in both sides
of all three new belly rows. `Dyadic`'s own rows check it against `i128`,
which is what still holds it. The doc should say so.

**NOTE-1. A positive belly under the least subnormal reads zero, and a
negative one reads `−5e-324`.** `harmonic_belly_past` takes the quotient's
lower end, while `read` beside it goes out of its way to keep a sign. In
999 of 46,477 draws answered past the range the sign differs from the true one, all
with the belly below the normal range. No caller can tell. Sure.

**NOTE-2. `exact_root_count` keeps the old rule.** `quartic.rs`: "by the
rule `depressed_quartic_roots` certifies on", and it still answers `None`
past the range, where the ladder now answers. Test support only, and its
doc says so. Sure.

**NOTE-3. A sibling still changes its reading on a turned frame's tiny
entry.** `f64::axis_foot` drops to the plain formula where any nonzero
input is under `2^-100`, which a second quarter turn's 4e-33 is. It never
refuses. On 1,600 poses with a datum 1.2e6 along the axis, 10 fell back,
the worst error 1.1e-16. The plain formula on an oblique axis at 1e6 errs
by 1e-10, and I did not find a turned frame that reaches both. Unsure that
it matters. It is the same class, and neither row mentions it.

**NOTE-4. `a_belly_is_read_after_any_four_quarter_turns` is near CI's
bar.** 0.22, 0.22 and 0.30 s alone here, against 0.25 s for an added test.
This is a local build and not the gate's, so likely and not sure. Its
sequences of up to three turns never reach the fallback.

**NOTE-5. The belly's counts in the closed row are not re-derived.** I
reproduced the two quartic lines (8 of 324, 42 of 1,944). I did not
reproduce 48 of 39,366 or the 28 and 1,283 on the motion step.

## The claims

- **C1: falsified as worded, harmless.** Executed: 50,000 draws in 8 modes
  (tiny or subnormal in every entry, semi-axes far apart, cancelling
  bellies, `D` alone or `A` and `B` alone zero, near overflow), judged by a
  Python `Fraction` oracle. Where the belly is a normal number the worst is
  4.65u past the range and 2.54u within it. Where the terms or the belly
  are below the normal range the relative bound fails without limit (true
  1e-323, read 0). Both numbers are then under 1e-307 against a band of
  1e-12 or more, so no caller decides anything differently.
- **C2: stands (executed).** 30,000 triples, `Δ` from the Sylvester
  determinant of the quartic and its derivative: no wrong sign, zero
  exactly where the truth is zero, no NaN, worst 2.0u. The draws include
  repeated roots.
- **C3: stands (executed).** 0 changed bits in 11,333 inputs that the base
  answered (3,024 bellies, 8,309 quartics); every new answer was NaN. Both
  sides of the edge are within 5u of the truth and share its sign wherever
  the belly is a normal number, so no decision can turn there.
- **C4: stands.** Executed at `f64` through `line_torus_roots` and the
  plane × conic door, and at `Dual` on five quartics. Read only: `Probe`
  (through `f64`), `Sym` (the value channel is `T`'s), `line_conic`,
  `shell.rs`, `factored_crossing.rs`, `half_angle.rs`. The ladder's later
  rungs take a tiny `q̂` as biquadratic. No caller used the NaN as a refusal
  that it needed.
- **C5: stands (executed).** All 499 NaN bellies on the head have a
  denominator past the greatest `f64`, or within 0.1% of it. An overflowing quartic
  escalates with an `Invalid` margin, at `f64` and `Dual`. MINOR-4 has the
  one wording that is off.
- **C6: stands (executed).** The base refuses 8 of 324 and 42 of 1,944; the
  head none. Beyond the row, 120,000 scenes: quarter, half, twelfth and
  mixed turns and up to 40 in a row; five tori; rays along, across, off
  the axis, tangent and random; circles and ellipses at grazes from 0.1 to
  1e-13 of their size. No count or class differs from rest, nothing
  that answers at rest is refused, and off the tangent poses no root moves
  by more than 1.3e-13 of `R`. On the first 60,000 the base refuses
  290 that answer at rest. For the conics I compared the class and the
  number of crossings, not their places.
- **C7: falsified in part.** No remaining sentence promises poison past the
  range, except a dated progress entry in a closed `work/germ` row, which is
  history. The new sentences have MINOR-4's slips, and the `Interval` row
  has MINOR-3's.
- **C8: falsified in part.** Every added or restated row goes red for a
  belly or a quartic fallback put back to NaN, and `read` toward zero goes
  red in two. MINOR-1 and MINOR-2 have what does not.

## Deviations

None silent that I found. The unchanged `Interval` half is disclosed and
filed (MINOR-3).

## Style

Questions exercised: Q1 to Q8. The two that matter most are S1 and S2.

- **S1. One formula, five spellings** (Q1, sure). `A`, `B`, `D` and
  `A² + B² − D²` are now written in `plain_harmonic_belly`,
  `harmonic_belly_near`, `harmonic_belly`, `harmonic_belly_past` and
  `stored_belly::terms`, the last two both at `Dyadic`. `Δ` is written in
  `plain_quartic_sign_algebra`, `quartic_sign_algebra` and
  `quartic_sign_algebra_past`. Nothing ties the copies: MINOR-1's mutants
  are copies drifting with no row red. `exact/ring.rs` has a trait for one
  polynomial over several exact scalars, and `det3` is already read so.
- **S2. A row that compares the readings is the missing guard** (Q3, sure).
  The two functions are public and could be asked on ordinary inputs, where
  the other reading is known. The class is any filter with an exact
  fallback; `line_side`'s dyadic arm is where I would look next.
- **S3. `read` is a second `Dyadic::magnitude_above`** (Q1, likely). It is
  that function with the sign kept and the infinite case refused, private
  to `exact.rs` under a name that says neither.
- **S4. `…_past` says when and not what** (Q7, unsure). The functions are
  right at every finite input, not only past a range.
- **S5. Two exits, one closure** (Q7, unsure). `f64::harmonic_belly` runs
  `kept_exactly`, and then `exact::harmonic_belly` runs it again before its
  `None` can only mean overflow. A reader has to work out that the second
  `past()` is the overflow arm.
- **S6. The `7u` argument covers one path of two** (Q2, sure). In `Real`'s
  doc it is derived from `estimate`'s `2u` and nearest rounding. The
  fallback rounds outward and takes a lower end, which the text does not
  mention. My worst there is 4.65u, so the number holds.
- **S7. The torus row checks counts alone** (Q3, sure). A crossing that
  moved would pass. The module doc says "meets a torus alike".
- **S8. A doc line was left unwrapped** (sure). `quartic.rs`, rung 5:
  "rung 1 escalates); the construction rounds again (the resolvent's root,
  the factors'" runs past its neighbours' width.

## What was executed

- `geom-core`, `geom-brep` and `geom` fast sets, default ε: 6,100 passed,
  0 failed. The `Compiling` lines were confirmed.
- The unit's rows with their neighbours at 1e-6, 1e-9 and 1e-12: 28 of 28
  each time.
- `scripts/run-gates.sh`: exit 0. `cargo fmt --check` and `work.py lint`:
  clean.
- 18 mutants, switched at run time in one build, against 28 tests; then the
  same against the two rows below.
- Base against head: 80,000 inputs bit by bit; the base's scenes on one
  seed of 60,000 and the head's on two.
- Cost: the fallback takes 3.3 to 9.2 µs a belly and 1.7 to 3.4 µs a
  quartic where the usual path takes 1.6 and 1.1.

Only read: the callers listed under C4, DESIGN and the README sections, the
tracker rows. Not run: clippy, the slow set, `topo` and `sweep`.

## Rows to lift

For `exact.rs`'s `tests`. Both pass on the head. The first goes red on
every term dropped or turned, the second on the two unguarded exits.

```rust
    /// **The dyadic readings are the expansions' on ordinary inputs**,
    /// where every term counts: each part of the quartic's signs within
    /// a rounding or two of the other reading, and the belly within `8u`
    /// of the exact one, on both sides of its axes, held at its centre and
    /// on its arc. Red with any one term of a dyadic reading dropped or its
    /// sign turned.
    #[test]
    fn a_dyadic_reading_is_the_expansions_on_ordinary_inputs() {
        use crate::test_support::stored_belly::within;
        for (p, q, s) in [(1.5, 1.25, 0.75), (-2.5, 0.875, 1.25), (-1.0, -3.0, -2.0)] {
            let want = super::quartic_sign_algebra(p, q, s).unwrap();
            let got = super::quartic_sign_algebra_past(p, q, s).unwrap();
            for (want, got) in want.map(|e| e.estimate()).into_iter().zip(got) {
                assert!((got - want).abs() <= 2.0 * f64::EPSILON * want.abs());
            }
        }
        for phase in [(0.0, 0.0), (0.6, 0.8)] {
            for n in [[0.48, 0.6, 0.64], [0.0, 0.6, 0.8], [0.8, 0.0, -0.6]] {
                let curve = crate::StoredHarmonic {
                    at: [0.1, 0.2, 0.3],
                    axis: [0.0, 0.0, 1.0],
                    u_ref: [1.0, 0.0, 0.0],
                    semi: (2.0, 0.75),
                    phase,
                };
                let o = [0.4, -0.2, 0.7];
                let got = super::harmonic_belly_past(curve, o, n).unwrap();
                let slack = 8.0 * (f64::EPSILON / 2.0) * got.abs();
                assert!(within(curve, o, n, (got - slack, got + slack)), "{n:?} {phase:?}: {got:e}");
            }
        }
    }

    /// **A belly whose square overflows is read, and one with no height
    /// at all is zero**: the two exits of the exact reading no turned
    /// frame reaches. Red with either answering poison.
    #[test]
    fn a_belly_whose_square_overflows_is_read_and_a_flat_one_is_zero() {
        use crate::Real;
        let curve = |a: f64| crate::StoredHarmonic {
            at: [0.0; 3],
            axis: [0.0, 0.0, 1.0],
            u_ref: [1.0, 0.0, 0.0],
            semi: (a, a),
            phase: (0.0, 0.0),
        };
        let far = 2f64.powi(600);
        assert_eq!(f64::harmonic_belly(curve(far), [0.0; 3], [1.0, 0.0, 0.0]), far);
        assert_eq!(f64::harmonic_belly(curve(1.0), [0.0; 3], [0.0, 0.0, 1e-300]), 0.0);
    }
```
