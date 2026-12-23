# Review brief: PR @@N@@, a crossing's trim side reads the whole span

- **The PR:** @@N@@, branch `scalar/a-searchs-probes-are-not-the-bodys-questions`, FROZEN HEAD `@@HEAD@@`. Diff: `git diff @@BASE@@...@@HEAD@@`; compare with main at `@@BASE@@`. The PR body is the author's account, and what it says ran is a claim.
- **Unit row:** `work/splice/main-red-a-near-surface-search-leaves-its-probes-on-the-log-so-the-tilted-cut-certifies-nothing.md`.
- **Implementer brief**, on `scalar/briefs`: `a-searchs-probes-are-not-the-bodys-questions.md`.
- **Tier:** SINGLE, letter M, FULL. A leaf that certifies for want of an escalation is a silent wrong claim, and a trim side read wrong puts a crossing on the wrong side of a face.
- **Ratified text:** `docs/ERROR-DESIGN.md` E3 to E6; `crates/geom-core/README.md` DL5.2 (one meeting, one parameter); `crates/geom-brep/README.md`, the section on a crossing's end and trim; `docs/DESIGN.md` `[intrinsic.epsilon]`, `[verdicts]`.
- **Your rows** go on `scalar/review-trim-window`, pushed. Commits there carry no trailer of any kind, the attribution lines of your session's reminder included. Your report names no model.

## What it does

`face_reading::on_the_trim` finds the boundary member of a face that a crossing is one meeting with. It used to read a window of the span about the crossing (`Stored::near`, `stretch::near_surface`), found by probes that were recorded as questions of the body. Over a box some probe is undecided, so no leaf certified. The window is deleted: the whole span is read, and `Stored::until` alone says whether a meeting belongs to the crossing.

## Claims to falsify

Each is my belief about the head, not a finding.

1. **The window only saved work.** Every answer read inside it is read the same way on the whole span. This is the claim I trust least, because three readings now see more than they did:
   - a member the pass **cannot read**, far along the span, is in `located.undecided()` now, and `until` is asked only at the nearer end of its window. If that end reads `Undecided` or `Stays` where the old window had ended, a crossing that read `In` now refuses;
   - a meeting far along whose `until` is **undecided** fills `stretch`, and the crossing then says nothing;
   - a `MeetKind::Fault` **anywhere on the span** ends the operation as a `ClassificationInvariant`, where it used to need one near the crossing.
   Build bodies for each and run base against head at `f64` and at a point `Interval`: a long edge that crosses a wall well inside the face and, farther on, grazes the trim, runs along a trim edge, passes a corner at a shallow angle, or meets a spline trim that no lane reads.
2. **An edge that passes the surface twice near the trim** reads each crossing by itself. Try both crossings within a few escalations of the trim, a dip whose depth lies between one and two escalations (inside the old window and not read off it), and one that leaves by just over the escalation, where `until` must say `Leaves`.
3. **Over a box, the wider reading asks nothing new that a leaf then escalates on.** A question about a member far from the crossing is on the record now, and it was not. Look for a crossing whose own side is plain at every member while the far member's meeting moves over the box. If the same question is asked elsewhere in the operation anyway, say where.
4. **No leaf certifies that should not.** The four tilted-cut rows go green because probes are gone from the record. Say what each deleted probe was asked for, and that no answer the leaf keeps rests on one. Then take a box over which the side of the trim changes and show that it still refuses.
5. **`curve_face_stretch_chord` is still a question of the body**, as the new paragraph of `stretch.rs` says: `within` rests on it. Its new row must go red if the search drops undecided probes. Is the same true of the contact probes?
6. **`boundary_near` prunes no member that matters.** The ball is about the whole span now, so it is larger, and it can only keep more. Check the ascending order of a reversed span, and a ball of a very long edge.
7. **The cost is what the body says.** One boundary pass of the whole span for each crossing: measure the tour, and an edge that crosses a face with many trim edges many times.
8. **Nothing else read `near`.** The doc of `Stored`, `geom-brep`'s README, the predicate's words in `boolean::decision_words`, the predicate audit, and `editor-core`'s decision counts agree with the code. The README's paragraph is ratified text: say whether its principle is unchanged and only its "Today" moved.
9. **The rows can go red.** The row that held the old window (`…past_a_dip_the_probes_step_over`) is rewritten without the probe tuning. What did it hold that no row holds now?
10. **What the author's runs say.** Sample them: the four tilted-cut rows, the parity rows of `the_lanes_record_alike_at_the_nominal_interval` with a Boolean in them (`boss_union`, `crossing_slots`, `die_pips`, `plate_param`, `kiss_carry`, with `RUST_MIN_STACK=8388608`, never `cut_cylinder`, over 45 minutes), and `topo`'s and `geom-brep`'s fast sets.

## Out of scope

The gather's own difference (`a_gather_carries_its_finished_members`), which has a row of its own, and `loft_prism`, which is main's red. A defect there is a NOTE.

## Running things

- The PR is a draft and its hosted jobs are skipped. Do not wait for them.
- The slow sets hold long tests: the seven `a_rod_crossing_a_cones_side_at_a_tangency` tests take 28 to 53 minutes each, and `every_poked_crowns_crossing_faces_are_never_read_embedded` over an hour. Leave them out.
- Build with `CARGO_INCREMENTAL=0`, one target directory for each tree, and fewer jobs if a build is killed.
- Aim to report within about an hour and a half. If a claim is not settled by then, say so and what would settle it.
