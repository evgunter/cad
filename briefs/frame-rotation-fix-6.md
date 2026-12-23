# PR 9031, fix pass 6

The review is delta read 6, `review/PR-9031/delta-6.md` at `10b38fa096` on `oneround/review-frame-rotation-9d26fa2c`, probes beside it. It read `1eb62173c2`; `df09918427` changes only the nextest config. Read it in full. This list replaces the messages of 2026-12-23 and lifts the hold on pushing.

1. **M1.** A held axis past the keep (9u) no longer panics: the axis keeps its bits where its own length passes the keep and is read over its length where it does not, so every repair ends in the one squaring that passes. Not a wider keep and not a refusing door.
   - The uncommitted edit of 01:45Z in `rigid_motion.rs` is this. If it survived, check it is whole and the row `a_frame_about_a_held_axis_is_stored_within_the_keep_at_every_length` is there once; commit it before anything else.
   - Rows: the reviewer's axis from `topo::ring_path::parallel` (`w·w − 1 = 11.47u`); `m.turn(d)` as the axis, through `squared_about`, `squared_about_stated`, `aimed` and `from_aim_and_reference`. Red with the last squaring dropped.
   - The callers that keep an aim beside the frame: list each and what it reads from its own copy. The frame's `w` is the axis from then on. Where a caller can read that, change it and correct the doc; where one cannot, tell me which and why before changing it.
     The reviewer swept none, and names two places to look first: `squared_about_stated`'s doc ("`w` kept bit for bit", `rigid_motion.rs:1807`), and what in `topo::ring_path::parallel` and after it compares its axis with the frame's `w`.
   - Correct the doc at `:203`: it says "measured", and the measurement was on axes already normalized.
2. **M2.** geom-core's roster line names `self.w`; the code reads `self.w()`.
3. **M3.** geom-brep's `within_band` census at 3 km now answers where main stalls. Re-pin it and say in the body what moved and why the answer is right.
4. **N1.** `relabelled`'s determinant assertion has no row: add one, or drop the assertion if its callers cannot break it.
5. **N2.** State in the test door's doc that a mirror is repaired to a rotation at `f64` and stored as given at `Interval`.
6. **The walk row** (`:6512`) cannot go red for a walk that skips the keep, since its sources are held. Give it a source that is not, or fold it into item 1's row.
7. **The body** lists all 13 of main's slow reds, not three, each with its item. File those that have none.
8. **Before the push**, on the final code: the slow sets of geom-core, geom-brep, topo and sweep (each red against main's own), the `ci` fast set, 1e-6 and 1e-12 of the first three, clippy, the gates.

Push once, send the head, and end the turn. Do not wait on the hosted gate.

## Added 2026-12-23 07:26Z: main conflicts

**After items 1 to 7 and before item 8's runs, merge main** (a merge commit, never a rebase). First commit and push any unsaved `rigid_motion.rs` fix to the wip branch, since that file conflicts. At main's head of 07:26Z the conflicts are in `crates/geom-core/src/linalg/rigid_motion.rs`, `crates/geom-brep/README.md`, `crates/geom-brep/src/pcurve_cache/mutants.rs` and `crates/sweep/tests/band_open_mixed_chain_shapes.rs`. Where both sides deleted something, take both deletions. Item 8's runs are then on the merged head, and each red is held against that main.

If `crates/geom-core/README.md`, "A stored frame", has a *Not yet* by then (PR 9965 adds it), drop from it what this PR makes true: that a product is kept or squared by a measured defect. Its other half, the step and `check_rigid`, stays for the unit after this one.
