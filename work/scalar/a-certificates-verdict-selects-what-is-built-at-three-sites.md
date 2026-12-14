---
id: a-certificates-verdict-selects-what-is-built-at-three-sites
kind: issue
title: A certificate's pass or fail selects what is built at three sites, so a scalar that does not certify builds a different body
status: closed
opened: 2026-11-25
closed: 2026-12-14
priority: P1
cost: M
parent: from-computed-claims-a-zero-tangent-at-a-dual
pr: 9170
branch: scalar/a-pick-decides-what-is-built
---


From the design fork ruled on `[ev]` PR 7719 (2026-11-25). DL5.3 now says: "A certificate's verdict never selects a construction: its refusal is a finding, or the gap of its lane." Two designers found three sites where it does today, by reading (`origin/main` of 2026-11-24; nothing run):

- `crates/topo/src/pcurves/mint.rs` `nurbs_iso_derive`, the `arc_rim` closure: `PcurveCache::certify(rim)` refusing with one of five kinds (`Err(PcurveCertifyError::Incidence(_) | …) => general()`) sends the circle to the general lane.
- `crates/geom-brep/src/pcurve_cache/certify.rs` `row_certifies`: `PcurveCache::certify(..).is_ok()` used as a test. Through `side_row_certifies` / `pair_row_certifies` it decides whether a boolean treats a rim as a row two spline faces share (`crates/topo/src/boolean/spline_known.rs`) and whether `side_image_of` keeps a picked image. That changes topology, not one row. It is `T: Decide`, and a dual reaches it.
- The iso schedule's measured step (`mint.rs` `iso_schedule`, `derive_chart_foot` → `computed_foot`): rows chosen from chart feet only the fitted lane solves; skipped where the lane is absent, so the body then holds a different row or none.

Asks: at each, the choice becomes the pick's own decision in construction code, and the certificate then checks it; a picked construction whose certificate refuses is a finding. Before changing the first: measure how many `f64` arc rims pass the pick and fail the certificate today (they fall back to the general lane now and would refuse). Sweep for others: certify `Err` arms that fall through to another lane, and `certify(..).is_ok()` used as a condition, across `topo`, `geom-brep` and `sweep` (`sweep/src/loft.rs` calls `pick_arc_rim`). The third site's feet are also a stored solved value entered outside the admitting door (`stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door`).

## What a dual does at the three sites (`boxfinish/bare-fields`, PR 9108)

A row door (`PcurveCache::certify` and the others) holds its record as the scalar holds one, so a dual row holds none. Its checks still run at a dual (`PcurveCache::through_the_door`): the dual's side runs them in dual arithmetic, which decides on the value channel, so its verdict is the base scalar's on the same values, and the record is dropped (DUAL-DESIGN DL3: no finish repeats a row door's checks).

- **`row_certifies`** (and `pair_row_certifies` / `side_row_certifies`, the SharedRow site): a dual takes the branch its base takes on the same values.
- **The `arc_rim` closure**: likewise.
- **The iso schedule's measured step**: unchanged by that PR. A dual holds no fitted lane, so it skips the feet its base solves. This is the one site of the three where a dual build can still differ from its base body.

Measured on the dual corpus before that PR (`origin/main` `9db260f0fa`, instrumented): `row_certifies` ran 20 times at `Dual64`, all in `path_sweeps`, and read false 0 times (at `f64`: 40 runs, all true). The arc rim and `edge_nurbs`'s `exact_arc_rim` ran 0 times at either scalar. So no corpus document took the other branch.

## Measured, 2026-12-13 (implementer lane, base `3220734c9`)

**The count.** A throwaway counter (not committed) logged, per test,
every place a certificate's refusal was turned into another lane or a
"no": site 1's `arc_rim` refusal arms, `row_certifies`' `is_ok()`,
`side_image_of`'s `false`, and `exact_arc_rim`'s fall to the fitted
path. Run over `topo`, `sweep` and `geom-brep` (13,240 tests, the slow
set included, release build with debug assertions; 36 tests failed in
this local run for reasons outside the counter's sites, among them
source-scope guards that read the counter's own lines) and over the
`demos/tour` suite and `demos/wild` (see the PR body for those two).

- **Site 1** (an `f64` arc rim the pick shows and the certificate
  refuses): 6 events at `f64` and 6 at `Interval`, all in one test,
  `a_circle_no_row_holds_ends_alike_in_every_form`, whose fixture bends
  the ring's bottom row on purpose: 4 at a bend in band and 2 at a bend
  past the band. Only the derive-only door `pcurve_of` moved: at the
  bend in band it used to answer a `General` image and now refuses in
  band. The mint already refused that ring at base (the general image's
  certificate refused, in the incidence read's lever), and it refuses
  past the band before and after. No body that built before refuses
  now.
- **Site 2** (`row_certifies`): 5 events, all in
  `geom-brep/tests/a_shared_row_is_certified_per_wall.rs`, the class's
  own unit rows. `side_image_of`: none. The boolean's spline pair never
  met a picked row whose certificate refused.
- `exact_arc_rim` (not a construction site; see the PR's sweep): 6
  events, all its own unit rows (`onpair_plane_nurbs` ×2,
  `spline_pair_arc_rim` ×3, `edge_nurbs::in_band_rim_rows` ×1; the
  first count said 3, the review counted 6).

**Site 3.** No change needed, read against the ratified text and the
designers' amendment. The measured feet are evidence (`FittedLane::
chart_foot`: "Evidence, not a certificate"), turned into candidate iso
lines that the probe judges (`probe_pick`): that is the pick. The
picked candidate is certified downstream (`certify_walked`), and its
refusal propagates as `PcurveMintError::Certify`, so no certificate's
verdict selects a row there. A foot that will not converge proposes
nothing and the schedule goes on (a search's own answer, DL5.2). The
lane's absence is a dual's alone (`Dual`'s `fitted_lane` is `None`;
`f64`, `Interval`, `Probe` and `Sym` hold it); there the measured step
is skipped and the general lane answers
`PcurveCertifyError::FittedLaneUnsupported`, which is not owed at a
scalar with no fitted door (`not_owed`): the whole face is carried
rowless, not refused, so a dual's body never holds a different row,
it holds none there. Whether that refusal should name
the measured step rather than the general lane is the only residue,
and is naming, not construction.

## Closed

PR 9170 (2026-12-14). At site 1, the arc rim the pick shows is the construction, and its certificate's refusal is a finding: `nurbs_iso_derive` no longer sends a refused rim to the general lane. At site 2, `row_certifies`' `is_ok()` no longer decides topology. The boolean's spline pair and `seam_intersection` read the picked row through `picked_pcurve_of`, and the row's own certificate (`certify_side_row`, the shared row's description certificate) is the check; its refusal is `BooleanError::KnownRowUncertified`, classed by its payload at the boolean's reading. Site 3 needed no change (above). Its one residue, naming, is `a-duals-skipped-measured-step-refuses-as-the-general-lane` (P4). The site mint's own selection (`the-site-mint-clears-a-face-whose-derived-rows-do-not-certify`) was re-filed by this unit at P2 with `design: true`, with its `walk_cycle` arm, the sense-flip door and the lane's counts.
