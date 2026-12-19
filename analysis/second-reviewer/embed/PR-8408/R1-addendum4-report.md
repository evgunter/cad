# Merge addendum 4, PR 8408: merge 3 `c3e36d6d14` (parents `4321b9f37a`, main `6629bfb3b6`)

**Verdict: APPROVE.** The merge changes nothing the unit decided and drops nothing of main's. One note on what main's `injective.rs` change reaches.

## Hunks read
- **`.config/nextest.toml`, the one combined-diff file** (`git show --cc c3e36d6d14`, three hunks), against both parents:
  - both sides' cost notes kept: the unit's slit-ring note, main's lens-at-one-vertex sliver and bar-tangent-to-a-pipe notes;
  - both sides' slow-set lines kept, in the filter and at the narrow-faces line.
- **Slow-set names, compared as sets** (every `test(=…)` in the file): 3,664 in the merge. Every name on the unit's parent is in the merge. Every name on main is in the merge except two, and both are the unit's renames: `narrow_faces_rows::…_refused_by_tier_3_a_distance_or_its_bracket` (the merge carries `…_by_tier_3_or_a_distance`) and the carvetail fold row's old name (the merge carries `…_the_pair_budget_or_a_part_in_the_band_and_never_holds`). Both renamed functions exist on the merged tree. No name is in the merge that is in neither parent. Nothing of main's slow set is dropped; the sliver, the bar and the rest-nested strut are all there.
- **File set:** `git diff --name-only 6629bfb3b6 c3e36d6d14` equals `git diff --name-only bf4bee2c0d 517f9b717a` exactly.
- **Auto-merges:** against main, `injective.rs` differs by `pub(crate) mod near_run;` alone, and `conic.rs` by the unit's `pub fn gauge_at` alone.
- **Hold sites unchanged:** `held.get_or_insert(r)` at `clearance.rs:2701`, `held.or(lower_refusal)` at `:2756`. `clearance.rs`, `clearance/part_distance.rs`, `cell_region.rs`, `extent.rs`, `extent/near_run.rs` and `carrier_distance.rs` have no diff between `4321b9f37a` and the merge; under `geom/src/cover` only two of main's test files moved.

## What main's `injective.rs` change does under the unit's reads
- **What the asks read from that file:** the boundary by key, and `plane_part_corners` for an undecided cell of a plane face.
  - `Boundary`: main's change there is a test fixture's `Tie` gaining an `ends` field. The edges, vertices and arcs the asks key on are untouched.
  - `plane_part_corners` itself is not in main's diff, but it calls `present_plane(piece, &[], &[], band)`, and main rewrote `present_plane`: the quadrant is now a closure, and a new arm presents "a convex face held whole". **So main's change does reach one ask read.** By inspection it keeps the premise the unit rests on: the new arm frames a corner at an end of a shared edge and the asks pass no shared edges, and where it did present, its rectangle holds the whole face, so every point of the face in the cell still lies in the hull of the corners. I did not prove that line by line. No row reaches this arm either way: it is the plane-part reading your survivor M7 and the filed P2 row already cover.
- **The verdicts the unit's rows assert:** they pass (below), so main's corner and horn readings move none of them at ε 1e-9. Main did not touch any of the unit's row files in this range.

## Rows run on `c3e36d6d14`, ε 1e-9, gate profile: 72 run, **72 passed**
- the unit's 54, as last round: `near_run_bodies` at both scalars 24, `cap_rows` 3, `part_distance::rows` 5, `injective::near_run::rows` 1, both hold rows at both scalars 4, `share_nothing_rows` 5, `narrow_faces_rows` 1, geom-brep `extent::near_run::rows` 11. No slow row was left out;
- main's 18 new `injective.rs` rows (every `#[test]` its diff adds): `lens_reading_rows` 15, `presentation_rows` 3.

## Not done
The gates, clippy, the census and the slow-set name check (the lane's); other ε; whole suites; main's known red in geom-core; the hosted run. I did not read main's 2,337 added lines in `injective.rs` beyond the hunks named above. If a fix commit lands on top I have not seen it.

Wall clock: about 75 minutes, 36 of them the build at one job.
