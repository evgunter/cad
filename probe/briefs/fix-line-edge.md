# Fix list: a line edge holds its line once (PR 9641), after its review

You are the implementer of PR 9641 (`boxfinish/line-edge-one-spelling`), frozen at `87e79cc769` for review. The review is in: APPROVE-WITH-FIXES, no MAJOR. This is the ONE list to act on; it is the orchestrator's adjudication of it. `docs/prompts/implementer-discipline.md` still binds you.

**Before anything else**:
- Merge main into your branch. PR 9104 (the two doors) has landed. The reviewer's trial merge built, but did not compile, at `crates/geom-core/src/linalg/unit_vec2.rs`, `impl MapScalar for UnitVec2`: `crossed_to` is gone, and `walked<W: Walk<T>>` is missing. With that one method ported, the geom-brep, topo, sweep and step-import libraries type-checked. The merged `.config/nextest.toml` carries `a_turning_sweep_at_interval…` three times: keep one.
- Then merge `boxfinish/review-line-edge` @ `b0fb92c00f`, which holds two rows:
  - sweep `swept::tests::a_placed_lines_description_is_its_carrier_bit_for_bit_unplaced`, red under the lerp put back, a reversed stride or half the length;
  - geom-core `a_plane_direction_crosses_a_records_map_as_lifted_does::…`, red under the crossing carrying raw numbers across kinds or re-deriving. It uses `scalar_map::mapped` and `lift::Embed`/`Bracket`, so port it to the two doors.

## Must-fix

1. **No row of yours tells the new spelling from the old.** With `SketchSegment::eval` put back to `a.lerp(b, s)`, every row of the PR stayed green over a 190-row targeted set. Only the review's row is red. You disclosed this for the closing row; it holds for every row. By `memories/review-and-dependency-policy.md` the unit's subject untested is blocking. Taking the review's row (above) answers it; check that it is red under the lerp after your merge, and say so.
2. **The far end is still spelled twice, with nothing at the type's door keeping the two together.** `SketchSegment::Line { a, b, director, length }` has four public fields.
   - **Two authorities today:** the description's end is `a + director·(s·length)` and the skin's net reads `b`. Agreement at `s = 1` rests only on `sweep::swept::sketch_segment` writing both from one side. A writer that parts them (`b` displaced 1e-3) turns 32 of 190 rows red, but a hand-built segment is never checked, and `pncad::sweep` re-exports `SketchSegment` and `segment_curve`, so it is a public route.
   - **A restatement:** `{ director, length }` restates `profile::Stride`, whose own doc exists to keep a bare director from being written beside a bare length.
   - **Fix:** the line variant holds its line once, with private fields: a `Stride` (or the one type that owns that pairing), and `b` only if the skin net needs it, set by the maker from the same side. It gets two makers: from a validated side, and `line_through`. Then `b` and the stride cannot part.
   - **If you keep `b` public:** say in the body why, and add a check at the type's door.
3. **`line_through(p, p)` evaluates NaN at every `s`**, `s = 0` included; the lerp gave `p`. At `Interval`, a chord whose box holds zero evaluates `[−∞, ∞]` for `s > 0`. It is reachable from `offset_axial::reauthor` and `move_mapped_endpoint` when a moved end lands on the other. The doc's "exact at `s = 0`" and the body's "`s = 0` stays exact" are false there.
   - **Fix:** a degenerate chord is refused at the maker, typed, and each caller carries the refusal out (`[loud-failure]`, `[failure.taxonomy]`). Write a row for each caller's route.

## Fixes

4. **`move_mapped_endpoint` has two authorities for the unmoved end.**
   - On a whole range (`topo::replace_face`) it takes the stored `a` and `b` and re-mints through `line_through`, so the moved line follows `b`. On a restricted range it reads `eval`. The two branches part by rounding.
   - The body's "the one reader of it is `segment_curve`'s control net" contradicts its own table.
   - Give the function one authority, and correct the body.
5. **The `UnitVec2` crossing.**
   - **No row:** carrying raw numbers across kinds, or re-deriving `v/‖v‖` at the target, turned no PR row red. The review's row takes this.
   - **A disagreement:** `scalar_map::mapped(&seg, &Embed)` into `Dual<Interval>` panics in a debug build, while `UnitVec2::lifted::<Dual<Interval>>()` on the same director returns an enclosure. In release the mapped route gives NaN. Two crossings of one witness disagree at one target, and the module doc's "no other target compiles" no longer describes the whole surface.
   - **The fix:** after the port, the crossing is the record map's leaf, which is the final state PR 9104's row `size-radius-ring-sheet-lifted-and-unitvec2-lifted-are-crossing-doors-beside-the-two` names. Make the two agree at every target that compiles, or make the target not compile. A debug assertion beside a poisoned value is neither (`[failure.taxonomy]`). The module doc's "Crossing scalars" says what is true after.
   - **One copy:** it was a third hand copy of the witness-kind branch (`UnitVec3`, `RigidMotion`). If the two doors give one home, use it.
6. **`step_import::adopt::mapped_self_description` is unpinned.** `length = t0 − t1` passes all 519 step-import rows, and no fixture imports a declared placed line on a certified edge. Pin the maker by a unit row that calls it directly: its description against its carrier, in both directions.
7. **The skipped jobs.** The change filter skipped `demos (tour + wild)`, the tour walk at 1e-12, the python suite, the step-export fixtures and `interval`, so "nothing moved on the tour corpus" has no run behind it. Run them, or have the hosted run take them (touch a path their filter reads, or run the commands locally), and report each, at step level where hosted.
8. **The `1e-14` bound on the restricted end is picked.** The reviewer measured the worst end-against-`b` over 200,000 chords: 2.14·ε·scale, about 2.4e-15 at that fixture. Derive the bound from the evaluation's error at the fixture's scale and say how, or state that it is picked and why that is enough.
9. **Text and tracker.**
   - The unit row is closed by frontmatter alone. It needs closing text, and its body still says in the present tense that the description lerps and that "the closing row is not written".
   - File the residues that are named only in the body: the skin net's deviation, the gate that no longer reads the points, the generic-reader blind spot, and the crossing's shape (item 5 may close it).
   - `segment_curve`'s error still says "zero-length chord" for a gate that now reads a stride's length.
   - In the body, state that a `line_through` description is wider at `Interval` than the lerp was: 2.6× at `s = 1` and 2.2× at `s = ½` on ±1e-6 boxes.
10. **The quotient arm.** `line_through` always takes the quotient arm, so a moved axis-aligned line loses the exact axis its profile mint gave it. That is the class of `a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners`. The reviewer was unsure. Check `offset_axial::reauthor` and both `move_mapped_endpoint` callers, and say what you find: a fix, a note on that row, or why it does not apply.
11. **Reds outside CI's scope.** `a_thin_slabs_end_faces_are_read_whole_in_every_pose` is red in the reviewer's container and has no file. It is red identically with the lerp put back, so it is not this PR's. Run it on the merge base. If main's, file it on GREEN's slate, which BOXFINISH takes where the red is ours. The two `a_cone_apex_meets_a_vertex` rows were red in a plain-feature fast-set pass there and are green hosted: say whether you see them.

## How to finish

- Push as you go. Mark nothing as done that a row does not show.
- Report ONE message to the orchestrator (`send_message`, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`), ≤120 lines:
  - each item's disposition;
  - the mutant table re-run on your new head (the lerp, the reversed stride, half the length, `line_through` swapped, the crossing raw and re-derived, adopt's length reversed, `b` displaced at the writer);
  - the skipped jobs' results;
  - the rows filed;
  - the new head and its hosted run, at step level.
- Then hold: the review delta read runs on that head.
- First, within ten minutes: one line with your estimate.
