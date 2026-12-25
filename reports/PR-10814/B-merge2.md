Reviewer B, PR 10814 at the merge, 2907b7e3b8b (parents b6bb72f29fe and main b958cb7f661).

**VERDICT: APPROVE.** The conflict resolution is right, and nothing I ran is red because of this PR. Five slow-set rows are red. All five are main's and have open tracker rows (below).

**The resolution, against both parents.** I redid the merge by machine and compared. The merge commit differs from the automatic result in four files only.
- **`overlap.rs`:** the two import lines, both kept.
- **`census.rs`, `touch_arc.rs`:** main's `carrier_read` now returns a named `CarrierRead` in place of a pair. The author's three new callers (`Runs::course`, `face_cone`'s `departure`, `Course::of_edge`) take `curve` and `params` from it: the same values as before.
- **`census.rs`, `shared_interior_witness`:** the branch's side is kept, so a probe on an edge carries no parameter. That is right: `Course::of_edge` finds it.
- **The counts file:** `touch_arc.rs 1` from the branch and `validate.rs 2` from main. The gate (`system-libm-calls.sh`) passes.

**What main changed without a conflict.** I read the parts under a corner, a touch or an arc, and nothing changes their readings at a point.
- A straight edge's departure now follows its course (`straight_edge::heading`), the same line that `Course` reads, so the two agree better than before.
- `on_carrier` decides more boxes to be on a line or a circle. Point readings are the same.
- `half_angle.rs` changed on both sides: main's `touched` flag and the PR's reading past a piece off the arc do not touch each other.
- Main brings no new caller of the corner or touch readings.

**Ran on the merge.**
- Straight corners: 15,114 of 15,114 right.
- Body survey, two seeds (one at sixths of a turn), 4,000 draws: output identical byte for byte to the one from before the merge.
- F1 poses: 0 wrong; they refuse as they should.
- The 29 tests main added in topo's source files: all pass.
- `arc_interiors`, `ray_order`, `touch_arc` and overlap rows at ε 1e-6 and 1.37e-12: 141 pass at each. At 1e-9 they ran in the suite.
- topo's own test suite at 1e-9: 6,133 of 6,309 rows ran, every `boolean` and `census` row among them, and 5 failed. The other 176 I cut for time; most are in `ring_path`, `torus_region`, `ruled_region` and `tongue_rows`.
- geom-brep's `curve_pair` and `half_angle` rows: 579 pass.

**The five red rows, so that a hosted slow run does not surprise you.**
- `offer_rows::every_withdrawn_tolerance_stays_withdrawn`: the text in main's open row, and red on this branch before the merge too.
- Three `chord_join::torus_ring_rows` (`a_run_on_a_spiric_oval…`, `a_run_on_the_tubes_top_or_bottom_circle…`, `a_torus_ring_run…`): the very counts that main's open row records at d62e6b56e91.
- `live::tests::production_reads_an_edges_curve_only_through_the_view`: names `live.rs`, which is identical to main's; red before the merge too; main has an open row.
I did not build main itself to see them red there.

**Not checked:** those 176 rows, topo's integration tests (`census_words` among them, which this PR edits), other crates, clippy, the other gates, docs. Main has moved on since b958cb7f661. PR 10984 (an on-carrier gap over a box) is in that later part, 