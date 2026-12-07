PR 8613 DELTA read, fix-pass head 97479a8958. The container was intact; no rebuild needed. Done in about one hour. Unread items are listed at the end.

**Verdict on the delta: APPROVE-WITH-FIXES.** No MAJOR remains. The remaining findings are one MINOR (census attribution) and prose notes.

**1. F1 (MAJOR): closed. DEMONSTRATED.**
- Cause and site match. 9cc85e7b82 reads each traversal's ends from `Lift::joint_point`/`exit_point` (trimmed.rs:3213-3220) instead of the image's end. That is the dust my probe showed: the rim at v = asin(2.8e-16) entering the window.
- Re-ran my own differential: same 1,014 rows, same base a567e859fd output, release build in my own target directory.
- **Greater than base: none.** Hemisphere (ball minus box at y ≥ 0): 26 sphere triangles at δ 3, 1 and 0.3, with one row at y −0.707. Base has the same; the frozen head had 40.
- **Fewer than base: 4 bodies, 18 rows, all moved since 9cc85 and not present there:**

| body | face | base | head |
|---|---|---|---|
| ball-box tilted I | S | 462 / 4405 | 460 / 4400 |
| ball-box tilted S, U | S | 598 / 5645 | 596 / 5640 |
| ball-rod wide I | Cy (×2 faces) | 22 / 38 / 66 / 206 | 20 / 32 / 56 / 152 |
| ball-rod wide I | S (×2 faces) | 38 / 108 / 282 / 2346 | 36 / 102 / 272 / 2292 |
| ball-rod wide S | Cy (×2 faces) | 22 / 38 / 66 / 206 | 20 / 32 / 56 / 152 |
| ball-rod wide S | S | 88 / 258 / 632 / 5876 | 76 / 246 / 612 / 5768 |
| ball-rod wide U | Cy (×4 faces) | 15 / 26 / 44 / 137 | 14 / 23 / 39 / 110 |
| ball-rod wide U | S | same as wide S | same as wide S |

  - ball-box columns are δ 1e-2 / 1e-3; ball-rod columns are δ 1e-1 / 3e-2 / 1e-2 / 1e-3.
  - All of these are closed, wound, and within δ (dev/δ ≤ 0.994).
  - Not attributed by a run. The only mesh/src change main made between 2e4b4e04 and 720795bab8 is PR 8331 (near-pole circle chord schedule, chords.rs +1306, new schedule.rs), the likely cause. A run on main 720795bab8 would settle it; I did not build main.
- **Refuse / panic / check / over-δ against the frozen head: none.** 1,003 meshes, all ok, 0 over δ. The 5 ring-frustum `Triangulation` rows are unchanged from base.
- **Mutant MUT_F1** (ends read off the image again, env-gated, reverted): `a_rim_corner_is_the_lifts::a_rim_corner_is_the_lifts` reds, as does `route_rows::an_obliquely_placed_washer_meshes_to_its_pinned_bytes`. Nothing else reds in route_rows, d9, swept_faces or winding_rows. The pin is live.

**2. Per item**
- **F2: closed.** MUT_M1 (on_their_rows a no-op) reds both rows of `a_thin_lemons_poles_are_its_rows.rs` at default ε with `SphereTrimShape{PastPole}`, as their doc and the function's doc say. The nearest-copy part's row is in sweep (conical football); I did not rebuild sweep, so that red was not re-run.
- **F3: closed.**
  - The floor row asserts 16 triangles at δ 10, 2 and 1e9.
  - With on_their_rows off it reds on PastPole before the floor is reached, so that row needs both. My floor mutant ran on the frozen head; I did not re-run it here.
- **F4: closed by inspection.** `boundary::tests` asserts None at two uses and Some((0,1),3) at three. An `n > 3` mutant would red at three.
- **F5–7: closed by inspection.**
  - `walkable` takes `singular`, and `at_a_pole` is gone.
  - `straight_sides` is one map from `straight_row`, read by the walk and by `developed_runs`; `carried_by_a_line` is gone.
  - The ChartSingularityNotAVertex argument is now cited at the doc.
- **F8: closed.** The text and errors.rs row name the three cases and assert that no cure phrase appears.
- **F9: half-closed.** `Routed` and `read_domain` are gone. "Plane or chart lane" is now decided by surface kind twice:
  - `route_of` (tessellate.rs:277);
  - `FaceLattice::of` (chords.rs:733), new in this pass, where it used to read the route's `Lane`.
  - (join.rs:346's plane check predates the unit.)
  - `Lane`, `Route`, `FaceRoute` and `Routes` all remain. MINOR-style, likely.
- **F10: closed, with a NOTE.** `boundary` is crate-private. Its module doc does not mention the fan census it now holds, and triangle sides are not "boundary". Taste, unsure.
- **F11:** not verified beyond the diff stat.
- **F12: closed.** The doc now says the row does not read the ball face's patch.
- **F13:** gate text only; not checked.
- **F22:** not reached.
- **F19: half-closed.** Its blind spot (paraphrases) still has live instances, all present-tense and false now. sure.
  - the_one_face_ball.rs:108-117 and :150-153: "one strip", "the strip meshes as the ball", "the strip reads the far half's lift", "the strip's turn round each apex". These describe the retired wrap strip.
  - reach_probes.rs:1302-1304: "The shape door decides that face is no rectangle (`props_rim_level`), so it goes to the chart lane's sphere arm". No door routes now.
  - route_rows.rs:247-250: "the circle's axis class lands in the band at the shape door … so the route sends the face to the chart lane without asking the door". It implies other faces ask the door.
  - Pattern I used, which F19's name/phrase sweep could not match: `the strip|shape door|wrap strip|rectangle lane`.

**3. Fresh instances**
- **F5: none found.** One apex decision (`singular`), and `straight_row` is the one predicate. walk_face's `unreachable!` now rests on the same two inputs.
- **F9:** a second statement of the route by surface kind (above).
- **stood_down vs loud_skip_marker!: not a pair.** The macro marks a feature-gated file at compile time; `stood_down` is a runtime print. Different jobs, both predate the unit. Note: `stood_down` is discarded on gating jobs by its own doc, so at ε 1e-12 the floor row and the poles row assert nothing and nothing reds on that. It is filed, so NOTE.
- **one_location_per_branch vs on_their_rows: two rules, not one twice.** on_their_rows moves a singular vertex's `v` onto its row. one_location_per_branch merges repeats of a vertex on one branch. Both run in face_polygon (trimmed.rs:2520-2525), one after the other. Taste: two adjacent mesh-side chart-point corrections are one place for the lift to own later (your PR 8697 row). unsure.

**4. New rows (style Q3)**
All fast-set by measured time:
- `a_rim_corner_is_the_lifts` (0.08 s) can red: MUT_F1.
- Both `a_thin_lemons_poles…` rows (0.07–0.09 s) can red: MUT_M1.
- `errors::the_open_loop_refusal_prescribes_no_seam_or_pole` can red by text, by inspection.
- `boundary::tests::three_uses…` can red, by inspection.

The thin-lemon rows go silent at 1e-12, as above.

**5. Census: MINOR, DEMONSTRATED.**
- I re-ran compare.py on base-mesh against fixpass-mesh; its table is identical to fixpass-mesh-compare.txt and to the body's mesh table.
- **Attribution gap.** The body says "Chart in both columns, fewer and greater: main's, not this unit's", resting on 4 measured tests: one mesh (spline_section_trims ball-inside 3v1) and three sweep. The mesh "chart" fewer/greater rows by test:
  - cone fewer: spline_section_trims 60
  - cone greater: reach_probes 25
  - cylinder fewer: quadric_pair_sections 108, reach_probes 36, spline_section_trims 409
  - sphere fewer: a_remnant 7, quadric 72, reach_probes 105, route_rows 12, spline_section_trims 372, trimmed 1, winding_rows 48
  - sphere greater: trimmed 3
  - torus meshes-now: iso_rectangle_door 6, mesh10r1 3, mesh10r2 3
  - Only spline_section_trims' one face was measured. The torus meshes-now class is not named in the body at all.
- **Partial run attribution (MUT_F1 on this head).** F1 is the fix-pass's one broad change to chart-lane faces. Reverting it moves no route_rows, d9, swept_faces or winding_rows pin except the oblique washer. So route_rows' ball-less-a-slab drop (final 4368 → fixpass 370 at δ/2 on face 4v1) is not F1's, and is most likely main's.
- swept_faces (26 rows) and winding_rows (48) have no count pins, so they stay unattributed. The 69 rectangle-cylinder fewer rows stay unattributed, as the body says.
- final against fixpass moves 1,336 chart rows in all.

**Ran:**
- the probe on 97479a8958 against my recorded base;
- the hemisphere diagnostic;
- MUT_F1 and MUT_M1 over a_rim_corner, a_thin_lemons, route_rows, d9_mesh_goldens, swept_faces and winding_rows;
- the thin-lemon payloads under M1;
- compare.py base→fixpass and final→fixpass with per-test counts.

**Read:** commits 9cc85, 06be2379, 0fb6025a, ce1bb2d5, 35619c0b, 39533434; the new rows; vacuity.rs; the PR body's census section.

**Not reached:** F11, F13, F14's README, F15–F18, F20–F22, the A/B/C/W items, the sweep and step-import rows (no sweep rebuild), and the render.

The checkout is clean at 97479a8958 and nothing was pushed. I read no other lane's work or the PR thread.

Style questions exercised: Q1, Q3, Q4, Q5.
