# Review of PR 10418

Head `5ee4f9933f9c5f95dcf228a5a4a80f145da7b0f9`, merge base `85c5af9bd`. Letter H, dual.

## Verdict: NOT-MERGEABLE-AS-IS

I found no wrong body: every body that built has the right volume and passes tier 3
where it was built. Cuts parallel to the axis work very well.
What blocks is MAJOR 1: the arc is carried on spans too long for the certificates that
read it next. Of plain cuts parallel to a generator, 7 of 32 refuse on a certificate, and 41
of 96 once the pair is moved, and a body that does build can fail tier 3 after a
rigid move. The PR's "What still refuses", its tracker rows and its tests say none of it.

"1 m cone" below: half-angle α, height 1 m. "Tilt f": the plane leans f·α from the axis
(0 parallel to the axis, 1 a parabola, over 1 an ellipse). "x": where the plane meets the
half-radius line, as a share of the height below the apex. Probes are on this branch;
`probe_bool` is `crates/step-import/tests/probe_bool.rs`, `probe_arc` is in `geom-brep/tests`,
`probe_speed` in `geom/tests`.

## Findings

**MAJOR 1. The arc's spans are too long for the edge's certificate, so built bodies do
not survive a move and many plain cuts refuse.** `conic_arc.rs::parabolic_net` (one span
"at any length") and `hyperbolic_net` with `spans_to_settle` (spans set by the 5/4 weight
alone). Sure. DEMONSTRATED.
- *A body that fails after a move.* α 10°, f 0.9, plane through (0.4·tan 10°, 0.3, 0), box
  `[0,5]×[−5,5]²`, ∩: builds, tier 3 clean. `transform_rigid` by 6 random rigid maps: 4
  fail tier 3 with `EdgeCertification{AnalyticRung3(Tube(ProbeSilent{rungs:20,refused:20}))}`.
  The Boolean run on the moved operands refuses at 4 of those 6 (`DescriptionUncertified`).
  (`probe_bool placed`)
- *How often.* α ∈ {2,5,10,18,30,60,75,80}° × x ∈ {.05,.2,.4,.7}, ∩ (`placed_why`):

  | f | as drawn, of 32 | at 3 random places, of 96 |
  |---|---|---|
  | 0 | 0 refuse | 2 tube |
  | 0.5 | 4 coincidence, 1 other | 9 tube, 10 coincidence, 1 other |
  | 0.9 | 2 tube, 1 coincidence, 8 other | 28 tube, 1 coincidence, 16 other |
  | 1 | 7 pcurve envelope, 4 other | 37 tube, 4 pcurve envelope, 12 other |

  Ellipse controls (f 1.1, 1.5) refuse 0 of 320 placed (`placed_map`). I did not split
  "other"; part of it is `CurvedPierceUnsupported`, the fixture's box edge at the wall.
- *An exact parabola near the apex, as drawn.* α 45°, x 0.05 or 0.1: `ResultInvalid{Pcurve{
  Certify{ResidualExceeded{EnvelopeTerm(Fidelity)}}}}`, whose text ends "may indicate a kernel
  bug worth reporting"; x 0.15 and over builds (`parabola_words`).
- *Cause of the tube refusals.* The PR says "the uniqueness tube is retired by the section's own
  two bounds". `intersect::tube_bounds` cuts each span in 8 axis-aligned boxes, and on this
  arc it answers "the crossing angle's sine has no positive floor". Same curve, same 60
  random poses, knots only inserted (`probe_arc bounds_by_pose`), bounds stated of 60:

  | α, f, x | as carried | each span in 4 | in 16 |
  |---|---|---|---|
  | 10°, 1, 0.4 | 18 | 60 | 60 |
  | 10°, 0.99, 0.4 | 0 | 60 | 60 |
  | 30°, 1, 0.05 | 9 | 60 | 60 |
  | 2°, 0, 0.4 | 0 | 52 | 60 |

  End to end, the same arc with each span cut in 8 (mutant `fine`), the same table: refusals at
  three places go 45 → 2 at f 0.9, 53 → 19 at f 1 (12 of them "other"), 2 → 0 at f 0; as
  drawn 11 → 0 at f 0.9 and 11 → 4 (all "other") at f 1; x 0.05 and 0.1 above build. At f 0.5
  the 9 tube refusals stay, so span length is most of the cause and not all of it.
- *Why the tests miss it.* The 13-pose row (`a_bar_through_the_cone_wall…`) cuts parallel to
  the axis; the parabola row stands at one place, where it builds.

**MINOR 2. A nearly parabolic cut ends as a kernel defect.** `plane_cone.rs` with
`conic_arc.rs::arc_over`. Sure. DEMONSTRATED (`near_parabola`). α 70°, plane 8.0 mm from the
apex, 2.2e-10 rad off a generator, 1 m cone: `JoinDesync{"a site lies on no component of its
section"}`, "kernel bug or corrupt reduction". 25 of 400 draws (tilt within 1e-6 rad, 1e-5
to 0.1 m off the apex) did this, on both sides of the parabola. The PR names a desync only
for a site between a hyperbola's two branches, and says it found no fixture.
The likely cause: a parabola decided Zero is minted with `K = 0`, and stands up to 1.9e-7 m
along the section from the true one (`probe_arc sweep`, mode 2). No wrong body came of it.

**MINOR 3. The window meter cannot refuse on the Boolean's path, and the module doc says it
is what bounds that drift.** `conic_arc.rs:84-98` and `:661`. Sure. BY-INSPECTION, and the
1.9e-7 above is measured. `arc_over` builds its window ends with `at_height`, from the
branch itself and with `K` already zero, so `window_on` compares the parabola with itself.
"The ends are metered: a window whose ends pass the meter has every point within it" is
true of `arc` on a caller's points and empty for `arc_over`.

**MINOR 4. STEP does not read these bodies back, unreported.** Sure. DEMONSTRATED (`step`).
Export works. Re-import refused all 12 hand cases in all 4 ops, the hex nut and two frusta;
the same bodies cut in ellipses or line pairs come back. The text says "a sphere or cone
face holding its pole or apex", which is false of a frustum wall. A row for the general
case exists (`work/importgate/the-singularity-pass-refuses-boundary-carriers-…`), but the PR,
which makes such bodies common, does not mention it.

**MINOR 5. A reader of the section value that the PR does not name.**
`step-import/src/build.rs::served_pair`. Sure. DEMONSTRATED (`step`, "frustum parabola"). It
refused typed for "carries no component"; it now gets the `Span` and passes it to
`running_with`, where `Curve3::reversed()` is `None` for every `Nurbs`
(`geom/src/curves.rs:1689`). The user now reads "internal: a built carrier that does not
reverse".

**MINOR 6. The new split row names a refusal I could not reach.**
`work/shell/split-beside-a-nurbs-edge-refuses-run-edge-carrier.md` ("Read, not run"). Likely.
DEMONSTRATED for my cuts: every split near a hyperbola edge stopped earlier, at
`Reduce(CurvedEdgeUnsupported)`.

**NOTE 7. `rehome_rings` reads later rings against a face that already holds moved ones.**
`chord_join.rs:6134`. `fate::rehome` reads every ring before it moves any, and says why. I expected
a wrong or refused reading here and did not get one: with a strut, a lone vertex or a joined
chain already in the new face, `ring_in_run` answered right for a ring in, a ring out and a
joined ring (`probe_a_second_ring_is_read_beside_a_moved_one`, 12 of 12, on a cylinder only).
What is left: a defect from the door replaces the paths' honest escalation (`Err(defect) =>
return Err(defect)`). Unsure that anything reaches it.

**NOTE 8.** `plane_cone.rs:308` drops the mint's reason (`arc.ok()`), so an `Escalated` or
`WindowOffSection` reaches the user as the limit "cannot yet write its arc", with no margin.
Sure. BY-INSPECTION.

**NOTE 9.** At 1e-4 scale one valid pair of 18 refused `Join(SectionInvariant)` ("no
outer-loop point … ring-lane island"), kernel-defect wording from an older refuser that
these bodies now reach. Likely. DEMONSTRATED (`random`, SCALE=1e-4).

## The ten claims

1. **Held for what it states at `f64`; its cost premise fell.** `sweep`, 5000 draws a mode,
   α 0.1–89.9°, scales 1e-4 to 1e2, apex to 1 km off: worst 3.6e-13 m off the cone, 0 section
   points missing, 0 ends inside the region, at most 22 spans. The handover refuses in a
   band ten times wide on each side and does not jump (`handover`). Near the parabola see
   MINOR 2 and 3; the long spans' price is MAJOR 1.
2. **Held.** 0 points missing at `f64`. At `Interval`, 1500 point-input poses list as many
   branches as `f64` does (`at_interval`).
3. **Held for the Boolean's readers, incomplete.** Readers: the section table and join,
   `section_cert`, `ring_path::of_section`, `interior_cuts::loop_cut_in` (needs runs),
   `offset_derive` (still refuses), `replace_face`, `offset_axial` and the split (use
   `plane_cone_section`, unchanged), and `served_pair` (MINOR 5).
4. **Held.** `probe_speed`: about 15000 random stretches, degrees 1–4, multiple and negative
   knots, weights 1e±4, runs at knots, reversed and past the start: 0 violations of the
   speed or curvature bounds, at `Interval` also 0, never wider than the whole-carrier
   bounds. Periodic loops still read the whole carrier.
5. **Held in what I ran**: no body had a ring on the wrong side, and NOTE 7's
   suspicion did not reproduce. The off-carrier and refusal arms are by inspection only.
6. **Held for volume and validity; "builds" fell at general tilts** (MAJOR 1). Volumes against
   an independent slice quadrature, both orders, four ops, additivity: `random` 132/132 at
   1 m, 36/36 up to 40 m, 14/18 at 1e-4 with 4 typed refusals; the hex nut cut flat by flat
   at 3 poses and scales. `hand` 12 of 14 build; 2 refuse `CurvedPierceUnsupported`.
7. **Fell**: tessellation, `check_mesh`, mass, STEP out and re-cutting (6 cutters × 4 ops × 2
   bases) all held; moving fell (MAJOR 1); STEP back fell (MINOR 4).
8. **Mostly held.**
   - `assert_body_is`: the pad is bounded, since `pinned_volume` panics where the pinned
     resolution is unmet. Reasonable.
   - `plane_cone_arc` 15/16: measured worst 0.976 on the row's own cases, and the bound has
     an argument (one of 16 even steps). Looser than needed today, not baseless.
   - 24 rulings: still red on `arc_short`, `drop_second` and `never_drop`.
   - `outcome_of`: wider only by a stated floor, ε·area/2.
   - the skipped case: weaker than it reads. The row stays green with `ring_in_run` flipped, so it
     says nothing of which side the door chose (see Style, Q3).
   - the deleted `probe_…` row: covered by `operand_gate_pose` on the same fixture.
9. **Held.** The two rows are red at the head at default ε with the messages their main-red
   rows quote. I did not build main. At `Interval` the hyperbola's arc never minted (708 of
   708 listed poses unminted) and the parabola's always did (329 of 329); neither lost a
   branch. Safe; the user sees the "cannot yet write" limit (NOTE 8).
10. **Mutants** (switched by `MUT`; the patch is `mutants.patch`). 16 sweep rows:
    `cone_join_lane`, the cone-wall bar and cut, and the four bites; plus the geom-brep rows.

| mutant | caught by |
|---|---|
| arc 10% short | 2 sweep rows, `every_plane_cone_pose…` |
| span weight ×1.0001 | 10 sweep rows, 5 in `plane_cone_arc` |
| near branch only | `every_plane_cone_pose…` only; no Boolean row |
| never drop a branch | 8 sweep rows, `every_plane_cone_pose…` |
| region not padded | **none** |
| `of_section` as on main | 11 sweep rows |
| `of_section` takes any component | no sweep row; `a_spline_arc_is_made_only_on_its_evidence` |
| speed: met spans combined the wrong way (greatest inf, least sup) | no sweep row and **not the new row for it**; only `on_carrier`'s `a_closed_splines_point_reads_on…` |
| speed: whole carrier, as on main | `a_cut_near_a_cones_axis…`, the 13-pose bar, `a_stretch_is_read_at_its_own_spans_speed` |
| `ring_in_run` flipped | the 13-pose bar, and both curved-face rows of `pending_ring_tests` |
| `ring_in_run` reads one vertex | no sweep row; `a_joined_ring_on_a_curved_face…` |
| no door for banded paths | the 13-pose bar at 1e-6 only, as the PR says; no topo row at default ε |
| undecided ring refuses, as on main | the 13-pose bar; no topo row |

## Deviations

- **Silent:** MAJOR 1, and MINOR 2, 4 and 5.
- **Silent, small:** the PR says "the uniqueness tube is retired"; it is only where the bounds
  are stated.
- **Reported, and as I found them:** the escalation near the axis at 1e-6, the split and
  offset doors, the deleted row, the 24 rulings, the two red rows, the trailer lapse.
- **Not in the PR's red list:** three slow rows of `chord_join::torus_ring_rows` are red at this head
  (verdict counts off their pin). An open main-red row holds them, and no mutant that puts
  back main's behaviour moves the counts, so I do not charge them to this PR.
- **Reported, not reached by me:** the site between a hyperbola's two branches.

## Rubric

- **Idiom and structure: 4.** One quadratic with knots put in is a clean idea, and
  `held_off_the_value` got simpler. `ring_in_run` is a second hand-written climb.
- **Test quality: 3.** Independent quadratures and most mutants caught; but no moved
  parabola, no built body moved and checked again, and the pad has no row.
- **Doc and comment honesty: 3.** The derivations are careful and "Least sure of" is candid;
  the window paragraph and the tube sentence promise what this path does not do.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for `conic_arc.rs` and `chord_join.rs`.
The four that matter most are marked **(*)**.

- **(*) Q1, `chord_join.rs:6322` `ring_in_run`.** It walks a ring's vertices, keeps the first
  escalation and lets the first decided vertex speak. `loop_side::side_of_a_loop_the_division_does_not_cross`
  is that walk, `fate::rehome` already uses it, and so does `ring_side` just below.
  The copies differ already: off the carrier is `Out` in `fate` and a defect here, and the
  doc explains the difference in prose. Class: a loop's side read by its vertices; look for
  other `loop_points` loops with an `escalated.get_or_insert`. Sure.
- **(*) Q2 and Q7, `ring_path.rs:1184` `of_section`, `pair_section.rs` `CarriedComponent`.** "Exact" is
  now the absence of three things (no certificate, no runs, no boxes), read by convention in
  one reader. A fitter that forgets its boxes becomes exact. The new row in
  `spline_fuzz.rs` shows it: a hand-made straight spline that lies on no such surface is
  accepted as a closed form. A type could say it. Class: provenance inferred from empty
  fields. Sure that it is convention; likely that it matters.
- **(*) Q5, `conic_arc.rs:38-43` and `:80-82`.** "One span at any length" and "a reader reads the
  weights a span at a time" put a duty on every reader. Two readers do not meet it
  (`tube_bounds`, the pcurve envelope), and nothing enforces or lists it. Class: a carrier's
  span rule chosen without the readers that budget per span. Sure.
- **Q2, `conic_arc.rs:266-269`.** `SpansUnsettled` still speaks of halvings and of the `cosh` of a
  half span. Spans are now counted by dividing by 4 and no `cosh` is read; the `Display`
  text says `cosh` too. Class: words left from the halving arc. Sure.
- **Q2, `conic_arc.rs:635`.** "A listed one clear of the region sound" holds only if its arc mints:
  a branch listed and not minted refuses the whole pair, as `never_drop` showed. Likely.
- **Q3, `sphere_island_rows.rs:743`.** The row `continue`s where every path reads nothing, and
  already did where re-homing succeeds. Since the door now answers more often, more offsets
  leave without an assertion, and nothing says on which side the ring went. Likely.
- **(*) Q3, `nurbs.rs:2962` `a_stretch_is_read_at_its_own_spans_speed`.** Every stretch it reads lies
  strictly inside one span, so the step that joins several met spans is never run. That
  step is what makes the bound true, and the row stays green when it is wrong. One older row
  about points on a closed spline catches it by accident. Sure.
- **Q3, no row for the pad.** Three widths of pad and a two-width drop are argued in the doc of
  `arc_over`; with the pad at zero every row I ran stays green. Sure.
- **Q4, `intersect.rs:46`, `plane_cone.rs:34`, `conic_arc.rs:1`.** "No curve kind holds either" now stands
  beside a carrier that is a `Curve3::Nurbs`. True of a named kind, and a reader will take it
  for "no carrier". Unsure.
- **Q6, "a site within the band of both of a hyperbola's branches reads as a desync, where it should
  escalate".** Disclosed in the PR body, and I found no tracker row for it. Likely.
- **Q7, `carrier_speed.rs:150`.** A clamped spline gets the tighter bound and a periodic one keeps the
  whole carrier's. The doc says so and gives no reason. Unsure.

## Run, not run, cost

- **Run:** the probes above at `f64` and default ε; `at_interval`; the four sweep modules, the
  apex module (7 rows ok and 2 red before my time limit), `plane_cone_arc`, the plane-cone value
  row, 48 topo ring and cone rows, 46 geom speed rows; 13 mutants over 16 sweep rows, 7 of them
  over topo; the 13-pose bar at ε 1e-6.
- **Not run:** main itself; the gates, clippy and `doc-gate`; ε 1e-12 and the rest of 1e-6; Booleans
  at `Interval`; editor-core, viewer and Python tests; `cone_operand_rows` to its end (9 of 13).
  `mutants.patch` applies to this head.
- **Isolation:** one glimpse to declare, below; nothing barred was opened. The PR had no conversation comments when I looked. A
  directory search over `docs/` printed one line of `docs/DUAL-REVIEW-LOG.md` (row DR-446, about
  PR 6466): it says nothing of this PR.
- **Time:** start 2026-12-24 06:38:48 UTC, end 2026-12-24 07:49:26 UTC.
- **Tokens** (my transcript, each message id once, up to writing this): input 173, output 93891, cache write 501071, cache read 19918480 (93 messages).
