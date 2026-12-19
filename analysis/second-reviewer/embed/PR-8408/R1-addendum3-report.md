# Merge addendum 3, PR 8408: merge 2 `4321b9f37a` (parents `517f9b717a`, main `289bf39827`)

**Verdict: APPROVE.** The merge changes nothing the unit decided and drops nothing of main's.

## Merges read
- **Merge 1 `c50ae8dec6`, `b173afe47b`, `a91260640d`:** read and approved in my last addendum; not re-read.
- **Closing commit `517f9b717a`:** not read, as agreed.
- **Merge 2 `4321b9f37a`:** read against both parents (`git show --cc`; my clone is deep enough that it shows the two true conflicts and no false ones).
  - `crates/geom-brep/src/lib.rs`: main's `Bounded`, `LeverSide`, `SpanGap`, `Spread`, `settle_at_bounds`, `settle_at_sides`, `span_gap_from_below` are all kept beside the unit's `NearRun`, `RunFrom`, `RunPart` and the test-support `with_near_run_start`. Your list omits `Bounded`; it is kept too.
  - `.config/nextest.toml`: main's new cost notes and slow-set lines are all there; the unit's four slow-set lines are kept; the fold row's line carries the unit's renamed row. One line resolves to main's side, the tongue rows' list: main added `the_control_tongues_needle_is_refused_at_its_tip_in_each_pose_that_builds`, the unit never edited that line, and the merged line is main's twelve names exactly.
  - File set: `git diff --name-only 289bf39827 4321b9f37a` is exactly the unit's files (`bf4bee2c0d...517f9b717a`). Nothing outside the unit differs from main, and no unit file fell back to main's.

## What main changed under the unit's reads (`bf4bee2c0d..289bf39827`)
- **`clearance.rs`, about 1,370 lines.** New refusals (`OpensWithinBand`, `MaterialUnread`), the buried-body reading, `Which::other`. The asks' call site and the hold are as the unit left them (`held.get_or_insert` at `:2701`, `held.or(lower_refusal)` at `:2756`). The verdict's order on the merged tree is: main's change of side (`Crossed`), then `Violated`, then the held or lower refusal, then `Holds`. So a held ask refusal is still outranked only by a conviction and still cannot be lifted by a certification.
- **`carrier_distance.rs`, 127 lines.** All in the end rule's run reading (`run_on`, the new `RunReading`, `run_within_reading`). `distance` and `reach`, the two functions the unit's floors and placement read, are not touched.
- **`cell_region.rs`, 10 lines.** `Ball::widened` added; the region and station readers the asks call are unchanged.
- **`extent.rs`, 347 lines** and **`injective.rs`, 536 lines.** Main's lever sides and span gaps, and its corner readings. Neither the unit's `extent/near_run.rs` nor `injective/near_run.rs` is in main's diff. I did not read these two line by line; the rows below stand for them.
- **`FaceSense`:** `face_sense.rs` unchanged since the last base; the asks read no sense.

## Rows run on `4321b9f37a`, ε 1e-9, gate profile
54 run, **54 passed**:
- `near_run_bodies` at both scalars with their slow set, 24 (the wall's foot, two-four-eight, the named-part rows, the controls among them);
- `near_run_bodies::cap_rows`, 3 (the fast row, the 17-chart scan, the off-face guard);
- `clearance::part_distance::rows`, 5;
- `injective::near_run::rows`, 1;
- both hold rows at both scalars, 4;
- `share_nothing_rows`, 5 (the slit pair and the whole slit ring among them);
- `narrow_faces_rows`, 1;
- geom-brep `extent::near_run::rows`, 11.

## Not done
The gates and clippy on this head (the author is running them), the endpoint census, other ε, whole suites, main's known red in geom-core (not run, not the unit's), and the hosted run. If a fix commit lands on top I have not seen it.

Wall clock: about 45 minutes, 40 of them the build at one job; the memory limit killed builds at two and three jobs earlier.
