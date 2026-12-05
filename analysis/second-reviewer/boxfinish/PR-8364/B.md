REVIEW — PR 8364 (boxfinish/unit-vec2) at frozen head da2c4afca8. Probes on <the review branch> (<commits>).

**Verdict: APPROVE-WITH-FIXES.** Two things must change before merge: MAJOR-1 (a public closure writes a non-unit UnitVec2) and the red hosted gate (MINOR-1). Nothing shipped builds a wrong body today.

## MAJOR
**M1. `UnitVec2::map_scalar` takes any closure, so the list of makers is not closed.** File: `geom-core/src/linalg/unit_vec2.rs`, `map_scalar`. DEMONSTRATED, sure.
- Within one Witness kind the closure's output is kept as is. From `profile`'s tests (outside geom-core):
  - `exact_x().map_scalar(|x| 2.0*x)` gives a UnitVec2 of length 2.
  - `map_scalar(|_| 0.0)` gives one of length 0.
  - At Interval, `x*3` gives a box `[0]×[3]`.
- A small stretch reaches a stored frame. Row `p1b_a_small_stretch_is_stored_as_a_frame`: at Interval, a 1e-15 stretch passed to `spun_onto` stores `u.x = [1.000000000000001]`, a point that holds no unit, and `rounding()` reports (0, 0) ("every mint there encloses a rotation"). Larger stretches poison. `on_radial` of the length-2 radial lands at (2, 0).
- This falsifies claim 2 and the body's "a director of length 5 is now unwritable (the field's type)". The filed row `a-free-standing-validated-segments-…` repeats that sentence.
- The repo already has the answer: `geom_core::lift::Lift` is sealed precisely because "a closure is no lift". UnitVec3's `map_scalar` has the same hole, so this is the precedent copied rather than fixed: the fix re-mints the defect it closes.
- Scope: the only caller in non-test code is test-support `ValidatedSegment::lift`, which passes `U::from_f64`. So this is a type-claim defect, not a wrong body.

## MINOR
1. **The hosted gate is red.** Run 47571476612 on da2c4afca8:
   - `gate ok` = failure, from `test (app)`. Its step "test (default eps…)" failed only on the fast-set time bar: `viewer::all frame_policy::a_mate_refusal_draws_every_copy_it_does_not_reach` took 0.376 s alone against the 0.25 s "added or edited" bar. All 5303 tests passed.
   - The gate counts that row as edited because the diff touches `viewer/src/pane/viewport.rs` (one `.get()`).
   - Everything else is green at step level: kernel (14087 pass; ε 1e-6/1e-12 rows; slow-edited 25; doc-tests), demos tour suite (99/99), python (wheel, suite including `test_binding_census`), lint (ruff, actionlint, gates, clippy, rustdoc), viewer wasm, mesh.
   - The demos job ran the tour suite only (the step is "demos tour suite").
   - `each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage` (slow; its file is edited) does not appear in the kernel log. I ran it locally: PASS.
2. **The module doc is false about crossing scalars.** `unit_vec2.rs` module doc, "Crossing scalars": "Into `Dual` or `Sym` there is no read". The code carries f64 into `Dual64` and `Sym<f64>` (and into `Probe`) with no assertion. DEMONSTRATED (p2, no debug-assert fires).
   - The carried pair's exact gram is −1.1e-16, so "at Sym the form is the formula, one over the reals" is false for it.
   - This contradicts the body's own "Decided in the lane".
   - No path outside test code reaches it (`lift_onto` is test-support), so nothing downstream relies on it today. sure.
3. **The table route of a verb's loop now stops earlier over a box, and nothing pins it.** DEMONSTRATED.
   - Setup: head's verbs-slab row with `Profile::new(.., lp.into_loop())`, against base's table pins.
   - `via cw` over the narrow box: base's table **finished**; head's table **refuses at the door** (DescriptionUncertified, MappedSource).
   - `bulge cw` (narrow) and `split circle` (wide) move check, not stage. `radius` (wide) goes back to ArcStartOnCarrier.
   - Ruled and accepted (minted directions on a table). But this is the one cost the ruling asked to measure, it is public (`From<ClosedLoop> for ProfileLoop` + `Profile::new`), and no row pins the table route over a box now. The only table-route row, `a_tables_arcs_radials_are_minted…`, is f64-only. likely.
4. **`reflected_across` fails at the format edges.** DEMONSTRATED (p3).
   - d=(1e-170, 1e-170): `d·d` underflows and the image is (inf, inf). Not a unit, and not poison as the doc says.
   - d=(1e170, 1e170): `d·d` overflows and the image is −u, a unit pointing the wrong way.
   - `normalized` prescales and handles both. The one production caller (`path.rs` tangent arc, `d` a chord decided under the band) keeps such chords out in practice. likely low reach.
5. **The row `every_maker_holds_a_unit_over_a_box` cannot see direction**, and its test is monotone the wrong way. DEMONSTRATED.
   - Five mutants of mine all stay green on it: quarter turn the other way, `of_angle` sin/cos swapped, `exact_y` returning x, `sensed` ignoring its sense, `Neg` doing nothing.
   - Its test `holds_a_unit` passes any box that touches the circle, so a wider enclosure only gets easier.
   - Each mutant is caught elsewhere, so the contract is pinned overall, not by this row:
     - A: `register_tangent_at…`, `each_producing_door_stores_a_unit_ray`.
     - B: `each_producing_door…`, `the_chord_director…`.
     - C: `register_radials…`, `register_tangent_at…`, `a_complementary_arc…`.
     - D: none of the lib tests; 13 of profile's integration rows (`recorded_directions`, `arc_onto`, `generic_replay`…).
     - E: `the_cusp_door_negates_the_ray…`.
   - The author's M1 and M3 re-ran red as stated.
6. **Rows and texts now false in a fact this change moved.** sure.
   - `work/ovoid/a-profile-segment-is-an-ellipse-arc.md` cites `check_directions`.
   - `work/told/profiles-validation-refusals-print-two-margins-exactly.md` cites `ProfileError::DirectionBelowSceneResolution`.
   - `work/boxfinish/the-extrude-mints-its-plane-normals-…` cites `Unit2`.
   - `work/boxfinish/a-constructed-loop-keeps-its-directions-beside-its-segments.md` (open) cites the `RecordedDirection::Kind` arm, now a debug_assert.
   - The filed free-standing row says "length is now unwritable" (see M1).
   - `work/boxfinish/a-recorded-radial-walked-…-far-poses.md`: the brief questions the old sentence about its own reading.

## NOTE
- **Far pose (claim 10b).** DEMONSTRATED. The far table validates at f64, as the body says. But extruded, both routes then refuse at the door on the same margin, 1.862645e-9: table at EndpointEnd, constructed at EndpointStart. Point-lifted to Interval, the table refuses in validation (ArcStartOnCarrier). So the deleted escalation stood in front of an identical-margin door refusal. What the filed far-pose row calls "unmeasured" is now measured: the door refuses.
- **Claim 8.** On base `check_directions` WAS run on a path outside test code: any verb loop sent through the public `into_loop` / `into_profile` / `From<ClosedLoop>` and then `Profile::validate` (the tour's rocker and tilted cut did). Those routes now strip the directions, so no check is lost. The framing "guarded only the deleted door" is wrong. The new `debug_assert!` (directions of the segment's own kind) is unreachable by inspection: ConstructedLoop makers are crate-private.
- **Brief corrections.**
  - Point 1's "`sign: T` becomes a sign type" was already true on base (`turn: ArcSweep`), so it is not a deviation.
  - `from-f64-sites.tsv`'s status for `lift_onto` is `fixture`, not `launders`.
  - Its 6 sites are: 2 witness crossings (`map_scalar(U::from_f64)`, which maps the closure per component and then encloses at Interval), 3 point lifts, and 1 doc-comment line.
- `turned_by` and `chord` have no caller outside tests (makers with no user).

## Per claim
1. Held, except MINOR-4. Checked edges:
   - `normalized` at 1e-310, 5e-324 and MAX: a unit.
   - `new` over a box holding 0: refuses Escalated.
   - `from_chord_radials` at x ∈ {0, 1e-300, ±0.5, 1, 1e150}, both turns: a unit. At 1e160 and NaN: NaN.
   - `radial_from` at s ∈ {−3, −1, 2, 1e6}, sweep 7: a unit, on angle.
2. Broken: M1.
3. f64→Interval encloses (lift row). Dual/Sym: MINOR-2. Shipped poison targets: none reach `UnitVec2::map_scalar` outside tests. Not separately exercised for `Sym<f64>→Sym<Interval>`.
4. Partly, by inspection. There are new second spellings, not stores:
   - `editor-core trace::heading_in_body` re-enters through `UnitVec3::checked(lift_vec(h.get()))`.
   - `mate::reach` squares the start radial (`squared_about_stated`), pre-existing.
   - No reader was found re-deriving a direction from points beside a recorded one.
5. Held, by inspection. `spun_onto` builds its quarter turn as `0 − c.y`, not `-c.y` (a signed-zero difference from `quarter_turn`).
6. Held where measured:
   - Tour census head vs base: rocker V38 E57 F21, vol 17.47606972321156; tiltedcut above/below V44/V4, vol 3.912922233516665 / 3.926990816987241. Sorted-vertex-bit hash identical.
   - Hosted goldens (editor-core fast set, tour suite) are green.
   - No profile/sweep corpus-wide direction diff was taken.
7. Partly broken: MINOR-3.
   - Python, editor-core and viewer route through `ConstructedProfile` / `ValidatedProfile` (`eval/wire.rs`, `py/doc.rs` loft).
   - `loft_body` accepts `ProfileLoop` sections, which now always carry none.
8. Held, with the NOTE above.
9. Held: identical bodies (census). It is the natural spelling (`validated`, as the GUIDE teaches). The old spelling's cost is MINOR-3.
10. (a) Held. Base with each verb validated **as constructed** reaches the same 30 stages as head, byte for byte (first 260 characters of each payload). So both moved pins are what the constructed route reaches; the old pins were the table route's. The table route is unpinned (MINOR-3). (b) NOTE far pose. (c) Read only.
11. Held, and measured. All 30 verb-slab cells (15 verbs × narrow/wide), constructed route: stages AND `SymCounts` (symbolic/numeric/frozen/refused/retried) are identical on head and base. Examples:
    - via narrow: sym 885 / num 1170 / frozen 5.
    - onto narrow: 753 / 1033 / 16.
    - circle narrow: 529 / 635 / 2.
    - radius narrow: 11 / 62 / 18.
12. Partly broken: MINOR-5.
    - The lift row is red on base with the stated payload: `[0.9486832980505138] × [0.31622776601683794] holds no unit vector`.
    - The renamed table row is red on base, run: base `circle(..).loop_.into_loop()` keeps 2 of 2 directions.
13. Held (NOTE). The roster entry and `gate_kinds_followed` were read.
14. Held: hosted python suite plus census, and ruff. My grep finds no removed name in code, stubs, GUIDE or viewer; only in the rows listed in MINOR-6.
15. Held. The README sentence came from eca9909b90 (fork 272's recommendation). The re-wording describes moved code; no decision changes.
16. The three filed rows:
    - Revolve `AxisFrame::dir_sk`: the same claim one function away (a sketch unit turned onto a frame).
    - Trace tangent: the same class.
    - Seg/sugar working directions: a different kind (predicate frames).
    - My sweep finds a fresh class: hand-written quarter turns of a witness (`verbs.rs` ×3) and hand-written UnitVec2→3-D lifts (×4). See Style.
17. Partly broken: MINOR-2. Further gaps:
    - The bound admits `Probe` (Inexact, carried) and nothing says what it means there.
    - `of_angle` and `normalized` at `Sym`: "one over the reals" is true, but nothing says the tier can fold it.
    - `new` at Interval refuses a box holding zero (p4).
18. Held. No `assert!` added outside test modules. The `map_scalar` poison is reachable only by a caller crossing into an unsupported target, which no code outside tests does.
19. Silent deviations:
    - Point 5's "nobody reads the frame afterwards" is false: `register_placed_carrier_ends` reads it.
    - `ProfileLoop::directions()` stays public and answers all-None for every ProfileLoop a user can hold.
    - Point 3's Dual/Sym deviation is reported in the body but not in the doc (MINOR-2).
20. Head vs base:
    - Run: sweep `each_arc_verbs_slab…` (pass); `a_lofted_cylinder_less_a_ball…` red on head AND base with the same payload `SplineCrossingUnsettled{edge 5v1, face 2v1, why: Reach}`, as filed.
    - Not run: editor-core slow set, viewer tests, wild suite. They cost too much here, and the hosted app job covers editor-core's fast set and the viewer.

## What the end-to-end exercise showed
- It solves the right problem. Bodies, stages and decision counts are unchanged where the verbs' directions travel.
- What is missing in practice is the type's own seal (M1).
- The new public loss is a user who writes `.into()` + `Profile::new` (MINOR-3). It is silent: the build just stops earlier over a box.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, and Q8 (whole `unit_vec2.rs` and `arc.rs`; `path.rs` not read whole).
- Q1, sure: `verbs.rs:350/374/516` write `Vec2::new(-dp.dir.get().y, dp.dir.get().x)` beside the new `quarter_turn` maker. Also `seg::perp`, `sugar::left_normal`, and `spun_onto`'s `0 − c.y`. That is 3+ spellings of one turn.
- Q1, likely: UnitVec2 → in-plane 3-D is hand-lifted in `UnitVec2::new`, `spun_onto`, `trace::heading_in_body` and `mate::reach`. No maker.
- Q1/Q7, sure: `map_scalar` is UnitVec3's copied verbatim, a core duplicated rather than shared. Taking `impl Fn` where `lift::Lift` exists is the trap (M1).
- Q5, sure: the module doc's Dual/Sym sentence (MINOR-2).
- Q3, sure: MINOR-5.
- Q4, sure: MINOR-6.
- Q7, likely: `turned_by` and `chord` are makers with no user. `ProfileLoop` keeps a public `directions` field/accessor that is all-None for every loop a user holds.
- Q2, unsure: the profile README re-wording leaves an over-long wrapped line ("…maker that made it. A door that needs…").

## Rubric
- Idiom/structure 3: a clean type, but it copies UnitVec3's open closure door and leaves hand quarter turns.
- Test quality 3: the lift and table rows are real and red on base, but the type's own row is direction-blind and the table route is unpinned.
- Doc honesty 3: the module doc and the body over-claim closure, and the doc contradicts the lane's Dual/Sym decision.

## Spec deviations
- Reported: Dual/Sym carried; sensed axes +0; table validation ignores held directions and `into_loop` strips them; demos re-spelled; `new` through the 3-D door; no misaimed-fixture row.
- SILENT: point 5's "nobody reads the frame"; the public `ProfileLoop::directions` is now vestigial; the doc contradicts the Dual/Sym decision.

## Executed
- Branch <the review branch>:
  - `profile/tests/review_unit_vec2_probes.rs` (p1, p1b, p2–p6).
  - The sweep test additions `review_verb_slab_decision_counts` and `review_far_pose_table_and_constructed_extrude`.
  - The tour census test (`demos/tour/src/lib.rs`).
- Base worktree (not pushed): the lift row; an into_loop probe; a constructed-route variant of the verbs slab row plus counts; the tour census.
- Head: the table-route variant (reverted).
- 7 mutants, each alone, against `geom-core --lib` + `profile --lib`; D also against `profile` whole.
- Read only: editor-core, viewer and wild paths; the README; the gate lists; the filed rows.

Defects to file outside this fence: MINOR-6's stale rows on the ovoid, told and boxfinish slates. UnitVec3's `map_scalar` closure hole (geom-core; the same defect as M1, pre-existing).
