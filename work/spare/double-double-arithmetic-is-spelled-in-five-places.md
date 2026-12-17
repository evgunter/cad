---
id: double-double-arithmetic-is-spelled-in-five-places
kind: issue
title: Double-double arithmetic (two_sum, two_prod, a Dd type) is spelled privately in five places beside geom_core::exact::two_sum
status: dispatched
opened: 2026-10-14
priority: P1
cost: M
refs: [ssi-enclose-carries-a-private-two-sum-beside-geom-core-exact]
branch: spare/double-double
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
