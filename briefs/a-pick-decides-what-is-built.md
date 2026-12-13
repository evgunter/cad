# Unit brief — a pick decides what is built; a certificate only checks it

**Branch** `scalar/a-pick-decides-what-is-built`, from base `3220734c95f080fd2d22d32fe344ef4b3e82ad6c` (origin/main).
**Row** `work/scalar/a-certificates-verdict-selects-what-is-built-at-three-sites.md`.
**Ratified text** `crates/geom-core/README.md` DL5.3: "A certificate's verdict never selects a construction: its refusal is a finding, or the gap of its lane."

## Measure first (before changing the first site)

How many `f64` arc rims pass the pick and fail the certificate today (they fall back to the general lane now, and would refuse after). Count them on what builds arc rims in the suites (`topo`, `sweep` lofts through `pick_arc_rim`, the tour and wild demos), with a throwaway counter you do not commit, and give the number and the bodies in the PR body. If the count is not small, or the refusals land on everyday bodies, STOP and report with the list: whether the pick should decide differently is then a question for the orchestrator.

## What must be true

At each site the choice is the pick's own decision in construction code, and the certificate then checks it; a picked construction whose certificate refuses is a finding (a typed refusal), never a fallback to another lane.

1. `topo/src/pcurves/mint.rs` `nurbs_iso_derive`'s `arc_rim` closure (`Err(PcurveCertifyError::Incidence(_) | …) => general()`).
2. `geom-brep/src/pcurve_cache/certify.rs` `row_certifies` (`PcurveCache::certify(..).is_ok()` as a test), through `side_row_certifies` / `pair_row_certifies`, `IntersectionDraft::shared_row`, `row_contact.rs` `analytic_shared_row`; its readers in `topo/src/boolean/spline_known.rs` and `side_image_of`. This one changes topology (whether a rim is a row two spline faces share), so say what each reader now decides on.
3. The iso schedule's measured step (`mint.rs` `iso_schedule`, `derive_chart_foot` → `computed_foot`): rows chosen from chart feet only the fitted lane solves, skipped where the lane is absent. If making this the pick's own decision needs the stored-solved-value question settled (`computed_foot` is a site of `work/scalar/stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door.md`, which designers are weighing now), do sites 1 and 2, write what you measured on site 3 into the row, and stop there.

**Sweep** for others: certify `Err` arms that fall through to another lane, and `certify(..).is_ok()` (or `.is_err()`, `matches!`, `if let Ok`) used as a condition, across `topo`, `geom-brep` and `sweep`; give the hit list with each hit's disposition, and your pattern's blind spot.

## Coupled lane running now

`scalar/pcurve-door-carries` turns the pcurve certify doors into certify halves reached through `T::certified(..)?`, and is told to spell these three sites through the bridge with their behaviour unchanged and to let your rewrite stand. Expect a conflict on these sites; merge its branch in if it lands first.
