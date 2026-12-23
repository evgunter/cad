# Review brief: PR 10148, a crossing's trim side reads the part of the span about it, by proof and off the record

- **The PR:** 10148, branch `scalar/a-searchs-probes-are-not-the-bodys-questions`, FROZEN HEAD `fc8ea0e28a5cb0bc1c90e47aabcd7745f1d3309f`. Diff: `git diff f173a0cc21cce223efd97e0e6c72126eab8e5dfc...fc8ea0e28a5cb0bc1c90e47aabcd7745f1d3309f`; compare with main at `f173a0cc21cce223efd97e0e6c72126eab8e5dfc`. The PR body is the author's account, and what it says ran is a claim.
- **Unit rows:** `work/splice/main-red-a-near-surface-search-leaves-its-probes-on-the-log-so-the-tilted-cut-certifies-nothing.md`, and `work/scalar/main-red-the-boolean-twins-row-reads-a-search-stepped-in-the-band-as-off-scale.md`.
- **Implementer brief**, on `scalar/briefs`: `a-searchs-probes-are-not-the-bodys-questions.md`.
- **Tier:** SINGLE, letter M, FULL. A leaf that certifies for want of an escalation is a silent wrong claim, and a trim side read wrong puts a crossing on the wrong side of a face.
- **Ratified text:** `docs/ERROR-DESIGN.md` E3 to E6; `crates/geom-core/README.md` DL5.2 (one meeting, one parameter); `crates/geom-brep/README.md`, the section on a crossing's end and trim; `docs/DESIGN.md` `[intrinsic.epsilon]`, `[verdicts]`.
- **Your rows** go on `scalar/review-trim-window`, pushed. Commits there carry no trailer of any kind, the attribution lines of your session's reminder included. Your report names no model.

## What it does

`face_reading::on_the_trim` finds the boundary member of a face that a crossing is one meeting with. It read a window of the span about the crossing (`Stored::near`, `stretch::near_surface`), whose probes were recorded as questions of the body. Over a box some probe is undecided, so no leaf certified. Now `Stored::part_about` gives the part: from the crossing outward it asks points at doubled distances (at most forty each way), and an end is the first one *decided off the surface*, or the span's own end. The probes are a choice, taken off the log under a new ledger row, F60, and they leave no K samples. `Stored::until` still says whether a meeting on the part belongs to the crossing.

An earlier form of this branch read the whole span. It newly refused 37 of 288 poses with two crossings at `f64`, and up to 132 over boxes. The author counts none now.

## Claims to falsify

Each is my belief about the head, not a finding.

1. **No answer rests on where an end lands.** The argument: an end is a point decided off, on the way to anything past it, so `until` would drop a meeting there. Two things to try:
   - `until` (`carrier_distance::between`) finds *its own* points to ask. Is there a meeting past an end that `until` alone would have read as `Stays` or `Undecided`? Then the end changes an answer. Is it always changed to the right one?
   - the surfaces with no distance here (a spindle's sheet, a spline): `off` answers no, so the part is the whole span. Does what the 37 refusals came from come back there?
2. **An end over a box is off at every member.** `off` takes a definite sign as off. Is that so over an enclosure, for each kind of surface, and across a sign (a point on one side at some members and on the other at others)?
3. **The part may be longer over a box than at the witness**, since a wide probe is undecided where the witness's is decided. The boundary pass then reads more members, and *its* questions are on the log. The certified lane compares verdicts exactly (E6). Find a box where the leaf's log holds a member's question that the witness's does not: does a leaf refuse that should certify, and is that the case the unit was opened for, moved elsewhere?
4. **No leaf certifies that should not.** The tilted-cut rows go green because probes are gone from the record. For the deleted ones and for the new ones, say what each was asked for, and that no answer the leaf keeps rests on an undecided one. Then take a box over which the side of the trim changes and show that it still refuses.
5. **An edge that passes the surface twice near the trim** reads each crossing by itself. Both crossings within a few escalations of the trim; a dip between one and two escalations deep; one that leaves by just over the escalation; and a dip that the doubled points step over, where only `until` can tell the crossings apart.
6. **`curve_face_stretch_chord` is still a question of the body**, as `stretch.rs` now says: `within` rests on it. Its row must go red if the search drops undecided probes. Is the same true of the contact probes? Is there another search in `curve_face` or `curve_pair` whose probes are recorded and that nothing kept rests on?
7. **F60 fits the ledger's rule** for a choice off the log (`docs/predicate-dimension-audit.md`), and the `disallowed_methods` expectation says why in terms that stay true.
8. **`boundary_near` prunes no member that matters**, reversed spans and very long edges included: the ball is about the part, by the carrier's greatest speed.
9. **The cost is what the body says**: up to eighty point readings for each crossing. Measure the tour, or a stage of it, and an edge that crosses a face many times.
10. **The boolean twins row** (`rim_dim_boolean_twins::boolean_margin_streams_scale_linearly_with_the_model`, a `probe`-feature row that only the nightly runs) is red on main since PR 9799 and is closed here. The author says that it passes with its test unchanged. Run it, and say whether `curve_pair_pose_parallel` is on scale for a reason or by the poses that the row happens to ask.
11. **Nothing else read `near`**, and the docs agree with the code: `Stored`, `geom-brep`'s README (ratified text: say whether its principle is unchanged and only its "Today" moved), `boolean::decision_words`, the predicate audit, `editor-core`'s decision counts.
12. **The rows can go red.** The row that held the old window (`…past_a_dip_the_probes_step_over`) is rewritten without the probe tuning: what did it hold that no row holds now? Try as mutants: an end taken at an *undecided* point, the doubling started at the far end, and one way's end dropped.
13. **What the author's runs say.** Sample them: the four tilted-cut rows, the parity rows of `the_lanes_record_alike_at_the_nominal_interval` with a Boolean in them (`boss_union`, `crossing_slots`, `die_pips`, `plate_param`, `kiss_carry`, with `RUST_MIN_STACK=8388608`, never `cut_cylinder`, over 45 minutes), and `topo`'s and `geom-brep`'s fast sets.

## Out of scope

`loft_prism`, which is main's red. A defect there is a NOTE.

## Running things

- Do not wait for hosted jobs.
- The slow sets hold long tests: the seven `a_rod_crossing_a_cones_side_at_a_tangency` tests take 28 to 53 minutes each, and `every_poked_crowns_crossing_faces_are_never_read_embedded` over an hour. Leave them out.
- Build with `CARGO_INCREMENTAL=0`, one target directory for each tree, and fewer jobs if a build is killed.
- Aim to report within about an hour and a half. If a claim is not settled by then, say so and what would settle it.
