---
id: double-double-arithmetic-is-spelled-in-five-places
kind: issue
title: Double-double arithmetic (two_sum, two_prod, a Dd type) is spelled privately in five places beside geom_core::exact::two_sum
status: closed
opened: 2026-10-14
priority: P1
cost: M
refs: [ssi-enclose-carries-a-private-two-sum-beside-geom-core-exact]
branch: spare/double-double
closed: 2026-12-19
pr: 9494
---


## What

Error-free transformations and a double-double type are written out
privately at each site that needs an extended-precision oracle, beside
the public `geom_core::exact::two_sum`:

- `crates/profile/src/dd.rs` (`Dd`, `two_sum`, `quick_two_sum`,
  `two_prod`; test-only), the oracle of `seg.rs`
  `circle_pair_points_sit_within_a_few_ulps_of_scale`;
- `crates/test-utils/src/cone_cut.rs` (`Dd`, `two_sum`);
- `crates/geom-brep/src/curve_face/conic_oracle/exact.rs` (`Dd`, `two_sum`);
- `crates/sweep/examples/conic_past_band_probe.rs` (`Dd`, `two_sum`);
- `crates/geom-brep/src/ssi/enclose.rs` `two_sum`, already filed as
  `ssi-enclose-carries-a-private-two-sum-beside-geom-core-exact`.

Each new oracle mints another copy because no shared double-double
type exists. Found at adjudication of PR 5032 (a fix that minted a
fresh instance of the duplication class).

## Fix

One double-double type with its error-free primitives, in
`geom-core::exact` (or `test-utils` for the test-only users), and the
sites above call it. Check first that the copies are the same
algorithms (`two_prod` by FMA or by splitting).

Swept with `git grep 'fn two_sum\|fn two_prod\|struct Dd'`; a copy
under another name (`fast_two_sum`, a tuple return) would escape it.

## One instance done (2026-10-26, easy-fixes lane)

`crates/geom-brep/src/ssi/compensated.rs`, a sixth copy the list above
missed, now imports `geom_core::exact::{two_product as two_prod, two_sum}`.
Its private `two_sum` and `two_prod` were the same algorithms, Knuth's
six-operation sum and the FMA product, so its bits do not move.
`fast_two_sum` and its `Dd` stay: `geom_core::exact` has neither.

Re-sweep on main d621f67e with
`grep -rnE 'fn (fast_|quick_)?two_(sum|prod|product)|struct Dd\b'` over
`crates tools demos benches`, plus `mul_add\(\s*\w+\s*,\s*-` for an
inline product:
- `enclose.rs`'s `two_sum` is gone (its row's fix);
- still open: `profile/src/dd.rs`, `test-utils/src/cone_cut.rs`,
  `geom-brep/src/curve_face/conic_oracle/exact.rs`,
  `sweep/examples/conic_past_band_probe.rs`;
- new, not listed above: `crates/sweep/tests/near_circular_sections.rs`
  (`Dd`, `two_sum`);
- inline closures: `topo/src/boolean/boxes.rs`
  `the_aimed_frames_rounding_is_a_few_ulps_of_the_point` (`two_sum`
  and an FMA product), and `topo/tests/review_m3_pr2.rs` (`two_prod`
  beside an imported `geom_core::exact::two_sum`).

The `mul_add` pattern cannot see a Dekker split product (no FMA). A
grep for the split constant (`134217729`, `Veltkamp`) finds none.
Neither pattern sees a sum spelled inline without a binding named
`two_sum`.

Moved from `work/issues/` to `work/reroute/` on 2026-11-03, when the `work/issues/` bucket was retired (Ev's direction, in chat); id and body unchanged.

**Two `Dd` types in one crate** (PR 6488 review, R2): `crates/geom-brep/src/ssi/compensated.rs` `Dd` (~:52, `pub(crate)`, with `fast_two_sum`) and `crates/geom-brep/src/curve_face/conic_oracle/exact.rs` `Dd` (~:28, `pub` behind `test-support`) now sit in the same crate, after `conic_oracle` moved there from `topo`. The one type the fix makes can start as either.

Moved from REROUTE to COMB on 2026-11-20, by `git mv`, when REROUTE merged into COMB: REROUTE held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one COMB carries.

## A use case beyond the oracles (ONEROUND, 2026-12-16)

PR 9001's walk along a conic against a torus could have answered 17 more carriers if a sign read in double-double, past a floor of its own, placed a root on its undecided arm. Each carrier is a circle 0.1 to 10 µm from grazing a torus. Ev deferred that sentence on PR 9001 on 2026-12-16 ("i'd be tempted to defer it and mark it down as one case for 'having a double-double type would be useful'"), since the case blocks no natural geometry. Without the sentence, those carriers refuse as a tangency. A shared production double-double type, with its operations' errors cited or proved, is what would make the case reconsiderable. An outward-rounded one, an `Interval` with double-double ends, would answer it with no new sentence about rounding. The walk's 16-value sum, which reads no sign, is the one production double-double read the walk keeps.

## Raised to P1 (Ev, PR 9001, 2026-12-16)

Ev: "since there are already five instances, double-double-arithmetic-is-spelled-in-five-places.md can be P1 … ie that seems like good evidence that this would actually be a worthwhile amount of complexity to add". Five private copies plus the deferred walk-root case above are the evidence for one shared type.

## Claimed by SPARE (2026-12-17)

Moved from COMB by `git mv` (COMB had no orchestrator on it). Re-priced
`E` → `M`: the re-sweep on main 0f273bd6 with
`grep -rnE 'fn (fast_|quick_)?two_(sum|prod|product)|struct Dd\b'`
finds the class grown to about a dozen private copies, including one
inside `geom_core::exact` itself (its private `Dd`) and new ones in
`topo` (`boolean/planar_lane_rows.rs`, `spline_region_rows.rs`),
`geom-brep` (`pcurve_cache/spline_incidence/rows.rs`,
`ssi/residual.rs`, `ssi/compensated.rs`) and `geom`
(`cover/tests.rs`, `cover/tests/held_arc_sweep.rs`).

## The walk's 16-value sum is read at `f64` (ONEROUND, 2026-12-18)

Section 2 of PR 9001 settled after rounds 15 and 16: the walk's
fourth-derivative bound on a torus, `Σ k⁴·|Aₖ|` over the amplitudes of
`F = G(G + 4Rρ)` interpolated from 16 point values round the turn, is
summed at `f64` (`crates/geom-brep/src/conic_distance.rs`,
`ConicDistance::step_fourth`), so the walk keeps no double-double read.
That makes it a use of this row's type rather than a sixth copy: the
sum is the one place the walk would take a shared double-double type if
one existed. On the batteries the double-double and the `f64` sums gave
the same verdict and the same roots on every row (2,982 and 3,426
carriers, 0 differing).

**The caveat, an ellipse against a nearly closed ring, measured
(2026-12-18).** There the 16 values of `F` run to about `(2R)⁴` while
the amplitudes of its third and fourth harmonics can be far smaller,
and the `f64` transform rounds each amplitude by about `u·max|F|`,
either side, times `k⁴` (up to 256) in the sum, so the bound can read
below the true `Σ k⁴·|Aₖ|`. Measured against the true sum
(`conic_oracle::exact::Truth::step_fourth`, every value and sum in
double-double) on every torus walk of the batteries v2 and v3 and a
family aimed at the case (nearly round ellipses, `a/b − 1` from 1e-2 to
1e-6, winding, along and tilted on the rings R 10 / r 9.9999, 100 /
99.9, 300 / 299.99 and 495 / 494.99), at ε 1e-8, 1e-9, 1e-12 and
1.37e-12: the `f64` sum reads at worst 1.8e-7 below the true one
(relative) and 2.1e-4 off either way. In the units each verdict is
decided in (the remainder it feeds, at each cell's width, near the
decision's threshold) that is at most 3.8e-4 of the old admission floor
`16·u·box` and 5.5e-5 of `32·u·D`; no clear, monotone or bisection
verdict and no answer changes with the true sum in its place. The
near-gap families are walls, whose walk reads no sum. A review's 672
further poses, read in a coarser measure (the remainder at the walk's
widest cell over its least ceiling, whatever the margin), found the
worst at 2.79e-2 of `32·u·D` (an arc-held ellipse against R 0.05 /
r 0.01 at (800, −600, 450)), still under the floor.
`conic_distance`'s `the_sixteen_value_sum_fits_under_the_admission_floor`
pins the worst poses of both, at a tenth of the floor. The sum stays a use of this row's type, not a
need: a shared double-double type would make it exact, and nothing
measured asks for that.

## Closed (2026-12-19, PR 9494)

`geom_core::exact::Dd` (`crates/geom-core/src/exact/dd.rs`) is the one
double-double type: addition by Joldes–Muller–Popescu Alg. 6,
multiplication by Alg. 12, division by Alg. 17, `times_f64` by Alg. 7
and the square root by Lefèvre et al. Alg. 8, each doc citing its
proven bound, checked against `Dyadic` by a fuzz and by a fixed witness
that tells Alg. 12 from the weaker Alg. 11. Every private copy the
sweeps found is routed onto it or disposed of with a reason in the PR
body (the Dot2 sums `Real::difference_dot` and `apex_ruling_miss` stay
off `Dd`: neither carries a double-word value). `cone_cut` and the
clamped `root`/`sign` now live in `geom-brep`'s `conic_oracle` test
support. Reviewed FULL on Opus 5.5 (no correctness finding), one fix
pass. The two follow-ups the review asked for are filed:
`an-interval-with-double-double-ends` (SCALAR) and
`a-double-double-sin-cos-and-dot` (COMB).
