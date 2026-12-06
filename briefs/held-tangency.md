# Lane `heldrecords/held-tangency` — P0, a record no lane reads is held on its citation at tier 3

Row: `work/heldrecords/a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation.md` (P0, M), read in full. `crates/topo/README.md` tier 3 / 3′ (the ratified end state: the census confirms every record; "held on its citation" is the shortfall), `crates/topo/src/census/confirm_only.rs` (`reading`, `decided_apart`, `ContactReach::NoLane`).

Branch `heldrecords/held-tangency` off `origin/main`; PR base `main`.

The pinned "still held" rows are the measure of done: each goes red when its kind is read, and is then rewritten to assert the read verdict (a false record refuses stale/contradicted; a true one confirms):
- `sweep a_record_no_lane_reads::a_false_record_no_lane_reads_and_no_axis_parts_is_still_held` (rod in an L's notch),
- `…::a_wall_against_the_cap_of_a_block_it_touches_along_a_ruling_is_still_held`,
- `…::a_cap_nested_in_a_bore_is_still_held_against_every_wall` (and the reviewer's tube-with-thin-rod twin, 16/16),
- `…::a_wall_in_the_notch_of_a_plane_across_its_axis_is_still_held`,
- `editor-core union_fold_face_face_touch::a_record_no_lane_reads_is_held_at_tier_3` (the TRUE record over the merged 298-long face: it must be confirmed, not refused).

Owed:
1. **Read what each `NoLane` kind needs.** The row lists the kinds. For each, either a reading (a lane that decides the pair: apart → stale; touching within the band where it was decided → confirmed) or a written reason at the raise site that it is unreachable by any door. Start with the row's "first thing to try" (the cylinder's radial direction as a separating axis in `decided_apart`), then the plane×cylinder-across-axis and skew-cylinder tangency, which is the TRUE-record case a suite reaches: the row asks for a reading over the extent the op decided the tangency at (`[ev]` PR 4951: a record "is read where it is minted and carried by lineage") or a certifier whose set holds it. If choosing between those two is a design fork the ratified text does not settle, stop and report the options with what you measured.
2. When no `NoLane` kind a door can reach is left, the body's bar is 3′ and `Bar::Tier3`-on-a-held-record goes. If kinds remain that no door reaches, say which, and leave the hold for them only, with the reason at the site.
3. Sweep per discipline §5: every site that raises `ContactReach::NoLane`, with disposition.

Review tier: single FULL review (certified reading on the census; Opus this sitting).

Standing rules: `briefs/common.md` on this branch.
