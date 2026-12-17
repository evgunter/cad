# Merge addendum to delta read 3, PR 8408 @ `a91260640d` (merge `c50ae8dec6` of main `bf4bee2c0d`, then `b173afe47b`, `a91260640d`)

**Verdict on the addendum: APPROVE.** The merge changes nothing this pass decided and drops nothing of main's.

## The resolution, against both parents
- **File set.** `git diff --name-only bf4bee2c0d c50ae8dec6` is exactly the unit's files: nothing outside the unit differs from main, and no unit file fell back to main's.
- **Two combined-diff hunks, not one** (`git show --cc c50ae8dec6`), both keeping both sides:
  - `crates/topo/src/injective.rs`: the unit's `pub(crate) mod near_run;` beside main's `impl Default for Boundary`. Against main, the merged file differs by that one line, as you read it.
  - `crates/geom-brep/src/lib.rs`: the unit's `NearRun`, `RunFrom`, `RunPart` and the test-support `with_near_run_start` beside main's `pub use face_sense::FaceSense;`. The author's report names only the first; this one is equally clean.

## `b173afe47b`
- `FaceSense::ALONG` is `Self(true)` (`geom-brep/src/face_sense.rs:24`), so it is the sense the old `true` meant at that `mvfs` call. It matches main's own conversion of its polyhedron builder.
- The unit's other fixtures (`sphere_cap_framed` and the rest in `test_support_fixtures.rs`) were converted by main to `ALONG` at the same calls; none now builds a body of the other orientation.
- One thing to know, not a defect: main's `Boundary::default()` now states the sense as `AGAINST` (what the old `bool` defaulted to). The unit's fixture rows build on `Boundary::default()`, and neither `part_distance.rs` nor `injective/near_run.rs` reads a sense (0 hits), so the asks are indifferent to it.

## What main's commits change under the unit's reads
- `clearance.rs`: 19 lines, all `FaceSense` at sheet-sense calls in main's own code and one census marker. Nothing at the asks' site or the hold.
- `cell_region.rs`: a moved import (`containment::arc_distance_floor`) and one marker. The region reader the asks call is unchanged.
- `injective.rs`: main's run junction, about 1,160 lines changed. The asks read from it only the boundary by key and the plane part's corners; I did not read main's change line by line, and rest on the rows below for it.

## Run on `a91260640d`, ε 1e-9, gate profile
- **73 rows, 73 passed:** every `near_run_bodies` row with its slow set (the wall's foot, two-four-eight, the named-part rows, the cap rows and the 17-chart scan), `part_distance::rows`, `near_run::rows`, both hold rows, the turned notch and the notch embedded across its arc, `share_nothing_rows` (the whole slit ring included), `narrow_faces_rows`, the fin crown at the gate's budgets, the clear tongue's pair, geom-brep's near-run rows, and the sweep's carvetail, closed-spine, flap, lens and two-bricks rows.
- **The endpoint census passes.**

## Not done
Gates and clippy on the merged head (the author reports them; I did not re-run), the 2500 s in-band notch row, other ε, whole suites, and the hosted run, which is yours. The closing commit from the reviewers' notes is yours to read, as you said.

Wall clock: about 30 minutes, nearly all of it the build, which the memory limit killed twice before it finished at one job.
