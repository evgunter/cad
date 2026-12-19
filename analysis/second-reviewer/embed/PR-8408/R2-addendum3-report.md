MERGE ADDENDUM 3 (R2): PR 8408. Covers merge 1 (c50ae8dec6, b173afe47b, a91260640d) and merge 2 (4321b9f37a, parents 517f9b717a and main 289bf39827).
## Verdict: APPROVE (both merges)
Neither resolution changes anything the unit decided or drops anything of main's. Nothing main moved changes what the unit's asks read. 50 of 50 near-run rows pass at ε 1e-9 on 4321b9f37a.
## Merge 1: c50ae8dec6, then b173afe47b and a91260640d
- `git show --cc c50ae8dec6` has one hunk, in `injective.rs`: the unit's `pub(crate) mod near_run;` beside main's `impl Default for Boundary`, both kept. `git diff bf4bee2c0d a91260640d -- crates/topo/src/injective.rs` is main's file plus that one line. The only other combined hunk is `geom-brep/src/lib.rs`'s re-export, a union.
- b173afe47b: `FaceSense::ALONG` is `Self(true)` (`face_sense.rs:24`, "outward normal is the chart normal"), so it is exactly the old `true`. Every near-run fixture `mvfs` (`near_run_bodies/rows.rs:69` and the `test_support_fixtures` seeds) uses `ALONG`, so none builds the other orientation.
- What main changed under the unit, 9e7425bc19 to a91260640d: no unit file changes (`part_distance.rs`, `near_run.rs` in both crates, `carrier.rs`). `contain.rs` and `cell_region.rs` (the point door and cell region the asks read) are module moves (`splitting::containment` to `containment`), message formats, and `FaceSense` at `set_sheet_sense`. That is no behaviour change at the asks' doors.
- Rows: my 1e-9 run on a91260640d was cut by the usage limit after 74 rows passed with none red, before its last slow tongue row ended. I did not re-run it, since merge 2 supersedes it.
## Merge 2: 4321b9f37a
- I diffed `git merge-tree --write-tree --merge-base=bf4bee2c0d 517f9b717a 289bf39827` against 4321b9f37a. Exactly two files are resolved by hand, matching your count:
  - **`geom-brep/src/lib.rs`:** the extent re-export is the exact union. Main's `Bounded`, `LeverSide`, `SpanGap`, `Spread`, `settle_at_bounds`, `settle_at_sides` and `span_gap_from_below` sit beside the unit's `NearRun`, `RunFrom`, `RunPart` and `with_near_run_start`.
  - **`.config/nextest.toml`, hunk 1:** both sides' blocks kept, the unit's four near-run lines and main's three (`a_buried_body…`, the lens cells, the notch-beside-a-ruling).
  - **`.config/nextest.toml`, hunk 2:** the tongue line is main's, a strict superset of the unit's that adds `the_control_tongues_needle_is_refused_at_its_tip_in_each_pose_that_builds`. The carvetail line is main's set with the unit's renamed fold row (the same tests after the rename).
- What main changed under the unit's reads, bf4bee2c0d to 289bf39827:
  - **`carrier_distance.rs` (+127):** only `run_within`/`run_reading` changed. `distance` and `reach`, which the floors and placement read, are untouched.
  - **`clearance.rs`:** on the merged tree, `part_gap`, the asks' call site, `held.get_or_insert` and `held.or(lower_refusal)`, and `ask_stand_in`/`FaceRead`/`RegionAsk` match 517f9b717a line for line.
  - **The unit's own files:** no diff from 517f9b717a to 4321b9f37a in `clearance/`, `injective/`, `extent/` or `cover/carrier.rs`.
  - **Not read line by line:** main's +536 in `injective.rs` and +347 in `extent.rs`. Neither touches the near-run module or NearRun, as the identical unit files show.
## Rows on 4321b9f37a, ε 1e-9, gate profile: 50 run, 50 passed
- topo, 39 passed:
  - `near_run_bodies` at f64 ×10 and Interval ×10;
  - `cap_rows` ×3;
  - `part_distance::rows` ×5;
  - `injective::near_run::rows` ×1;
  - both hold rows at both scalars;
  - `share_nothing_rows` ×5;
  - `narrow_faces_rows` ×1.
- geom-brep: `extent::near_run::rows` ×11.
- Left out for time: the slow `the_cap_scan_clears…`, `a_wall_whose_foot…` and `the_verdicts_are_the_same…`.
- I ran no gates this round (the author is running them) and did not run main's known `enclosure_mints` red.
Wall clock about 1 h 10 min (19:36–20:46Z), mostly the one-job build. No token figure is shown to me.
