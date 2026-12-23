# Review of PR 10081 at `839f41285e`

**Verdict: APPROVE-WITH-FIXES.** I found no cover that misses a point of its face, though I looked hard. "No verdict moved" is false at the operation level: some valid inputs that got a typed not-built refusal now get a kernel fault (finding 1).

## Findings

**1. MAJOR, DEMONSTRATED, sure. A ball beside a lemon it does not meet now reports a kernel fault.**
- `topo/src/boolean/ops.rs:7966` (`sphere_extent_scan`, the `other =&gt;` arm) raises `ClassificationInvariant { "extent scan: a surface kind neither the scan nor the section pass takes" }` for a spindle.
- Unit ball ∪ lemon (bulge 0.4) at centre distance d:

| d | base `a2b5a88c6e` | head |
|---|---|---|
| 1.41, 1.6, 2, 2.5, 3 | `CurvedPierceUnsupported` | `ClassificationInvariant` |
| 3.6, 5 | `ClassificationInvariant` | `ClassificationInvariant` |

- The defect is older than the PR. The tighter spindle box takes away the earlier refusal that hid it at every closer distance.
- Over 847 random operation outcomes run on both trees, 33 moved from a typed refusal to this fault. `BooleanError`'s docs call that variant "a kernel bug"; `[loud-failure]` wants a typed refusal for unbuilt input.
- It would be discharged by giving that arm a spindle answer (as its `Approx` neighbour has), or by a filed row plus a corrected PR body.
- Repro: `window_review_repro` on my branch.

**2. MINOR, DEMONSTRATED, sure. Other outcomes moved too, undisclosed and with no row.**
- Lemon ∪ lemon at d 1.41 to 5: refused on base, `ok 2 faces` on head.
- In the random runs 8 outcomes went from refusal to success, from 3 pose pairs. In all 3 the operands are truly apart, so these are gains.
- 6 moved to `Containment(KindUnsupported Spindle)`, 1 to `EdgeInFace`, and 3 changed their `CurvedPierceUnsupported` payload.
- Open rows that lean on "no boolean takes a spindle" need a look: `work/tesslane/no-door-builds-a-trimmed-spindle-face`, `work/spiricarm/a-spindle-sheet-has-no-section-with-anything`, and `work/tesslane/a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm` ("no boolean builds a ball beside a lemon's apex today").

**3. MINOR, DEMONSTRATED, sure. The several-loops half of `latitude_window` and `poles_held` is held by no row I ran.**
- Mutants: hull only the first loop's latitudes; sum only the first loop's turns. Each makes an unsound or wrong window on a seamless zone.
- Both pass the topo fast set (5,334 rows, plus 417 `review_` rows run apart), the sweep fast set (3,047), and the PR's own slow rows.
- My row `a_seamless_zone_lies_between_its_two_rims` passes on head and goes red on both.
- I did not find a boolean that builds such a face: a ball cut by a slab keeps its seam, so one loop.

**4. MINOR, DEMONSTRATED, sure. Further gaps in the fast set (claim 11).**
- Reading the last loop as the outer one: only the slow `every_cut_face_lies_in_its_cover` goes red, so a later `src` change is unguarded until the nightly.
- Treating "sums to 0, area not positive" as "holds neither pole": one fast row goes red, a spindle-sheet row in `clearance`. No sphere row does. My `the_rest_of_a_sphere_about_a_patch_covers_the_ball` does.
- Reading `u`'s slack at the equator radius when no pole is reached, and dropping the area's slack: nothing went red in the filtered run (945 fast rows plus the PR's slow file; I did not run these two wider).

**5. MINOR, BY-INSPECTION, sure. `ChartWindow::poles`' doc is now false.** `cover.rs:1726` says "`false` on every other carrier"; `latitude_window` sets it for a spindle's apexes.

**6. MINOR, BY-INSPECTION, likely. The spindle's missing azimuth has no open row.** The PR body discloses that a spindle wedge covers all the way round, and that an apple wedge covers its carrier's whole region. The only text in `work/` I found is inside the closed `a-spindle-faces-cover-is-its-whole-tube` (P1).

**7. NOTE, DEMONSTRATED (effect unsure). More non-finite tangents at `Dual64`.** Values match `f64` bit for bit. Directions of 124 whose support has a non-finite tangent, base → head: pole wedge 4 → 54, cap 2 → 52, lemon 4 → 36, lemon wedge 4 → 36, dish 4 → 76, cap wedge 80 → 81, ball 4 → 4. `dual.rs` says tangents never decide, and I found no reader of them.

**8. NOTE, BY-INSPECTION, sure. Open rows still name deleted code as live**, among them `work/onedoor/lane-prefixed-k-names-outside-their-lane` (lists the retired K names) and `work/splitdoor/sphere-and-torus-lanes-fall-back-on-a-boundary-edge-outside-their-circle-roster` (its first site is `sphere_chart_trim`). My grep listed about 20 more open or parked rows that I did not read one by one.

## Claims

1. **Covers hold their faces: held.** I rederived the argument. The probe checked 212,309 points on 1,146 bodies against an analytic oracle (profile and cutter membership, not the kernel's), and against the containment door for each face. Shapes: balls, dishes and spindles cut by coaxial sectors, tilted blocks, and walls through or just missing a pole; both senses; turned poses; 0 misses. It includes ε 1e-6 and 1e-12 runs, and radii 1e-3 to 1e3 for coaxial cuts. Most spindle cuts are refused by the kernel, so spindles were covered mostly uncut.
2. **`poles_held`: held.** Also checked: caps whose rim passes through a pole at 7 tilts × 4 turns, both faces; a quarter sphere with and without a vertex at the pole; rims grazing a pole by 1e-15 to 1e-2 at `f64` and `Interval` (252 read, 324 refused by the mint or fixture; the refusals I looked at were at a miss of 0). See finding 3 for the untested arm.
3. **Two-pole caps: held** by derivation and probe. Dropping the caps, dropping the south one, or halving them goes red in the fast set.
4. **Outer loop only: held.** Ringed faces in the probe, several with two or more rings.
5. **Tilted rim over pieces: held.** Reading ends alone goes red in the fast set.
6. **Deleted reading: held by inspection**, in part. Ring re-homing decides by containment before any cover is read. I did not re-trace every caller's band; I read the author's sweep and the tracker row.
7. **329 rowless reads: acceptable as filed**, by judgement. They are looser, and torus faces already read this way. I did not re-measure them.
8. **No verdict moves: broken** (findings 1 and 2). The half that matters most held: every pair newly called apart was apart.
9. **Every scalar: held for the bound**, at `f64`, `Interval` and `Dual64`. See finding 7.
10. **Closed rows: mostly held.** The four on other slates are closed correctly, since their subject is deleted. Findings 6 and 8 are the exceptions. `sphere-window-re-reads-the-loop-on-every-reach` also closes while saying readers still re-read the cover per direction, with no open row for that.
11. **Tests go red: partly** (findings 3 and 4).

## Spec deviations
- **Reported:** cylinder and cone arms read no window; rowless faces lose theirs; the band premise now carries spheres and spindles; tilted cuts through the seam still read the ball; spindles read no azimuth (reported, not scheduled).
- **Silent:** the moved boolean outcomes.

## Rubric
- **Idiom and structure: 4.** One door, one builder, about 1,000 lines of parallel reading gone; the latitude fold is a second fold beside the first.
- **Test quality: 3.** Strong sampling rows with an independent placement, but a new arm no row exercises.
- **Doc and comment honesty: 3.** The proof checks out; one field doc is false, and the PR body's headline claim does not hold.

## Style
Exercised: Q1 to Q8. The three that matter most are marked **(!)**.

- **(!) Q1, likely.** `latitude_window` (`cover.rs:2285`) folds latitudes itself beside `PeriodicChartWindow::step`: another hull, another whole-turn constant with its own `owed(...)` note, another test for reaching a pole. `sphere` (`:1605`) means "within the floor radius of the axis" by `poles`; `latitude_window` means "held, or the clamp got there". One field, two meanings.
- **(!) Q7, likely.** A whole turn is stored as a numeric window and recognised again by `width &gt;= TURN` in `finish`, `sphere`, `window_cover` and `clearance::window_of`. `CoverSpan::Whole` already names it. This looks like a class: I would look wherever `injective::TURN` is compared with a width.
- **(!) Q2, likely.** `PeriodicChartWindow`'s doc is about 150 lines, and the proof is spread over it, `latitude_window`, `poles_held`, `is_bounded_side` and `window_of`'s carrier list, which restates it. I found the proof true, but a reader has to join five places, and a change has five to update.
- **Q2/Q3, likely.** `open_loop` still handles several loops, but the production door only ever hands one. Only test rows pass more.
- **Q4, sure.** Stale torus-only wording: `face_window_steps` ("the face cover's torus arm", `:1819`; "the whole tube", `:1849`) and `boxes.rs:2100`.
- **Q5, unsure.** `ChartChannels::ends` is `Some` for a sphere and a spindle, but `finish` branches on `u` and `ends` together to mean "sphere". A carrier with both would silently take the sphere's path.
- **Q7, unsure.** For a face its loop does not bound, `signed_area` can run twice, once in `is_bounded_side` and again in `poles_held`.
- **Q2, sure.** Unwrapped doc lines at `face_cover_unlifted` and `face_cover_within`.
- **Q6, likely.** The cost and differential tables were taken before the merges and nothing re-takes them. The body says so, and no code computes with them.

## Rows worth keeping
Branch `boxes/one-chart-window-review-XXXXXX`, commit `REVIEWCOMMIT`:
- `topo/src/boxes.rs`: `a_seamless_zone_lies_between_its_two_rims`, `the_rest_of_a_sphere_about_a_patch_covers_the_ball`.
- `topo/src/pcurves/lift_agreement_rows.rs`: `review_faces_with_a_pole_on_their_boundary_lie_in_their_covers`.
- `topo/tests/props_sphere_cap_door.rs`: `review_a_cap_whose_rim_grazes_a_pole_lies_in_its_cover` (11 s; trim it first).
- `sweep/examples/window_review_{probe,verdicts,repro,dual}.rs`: probes, not for merging. The repro would make a good row for finding 1.

## Ran, and not
- **Ran:** the probes above; the verdict comparison on two worktrees (stopped by time limits, 847 outcomes in common); 15 switched mutants on 945 selected fast rows plus the PR's slow file, 3 of them on the wider topo fast set, 2 on sweep's. The new rows passed before I ran rustfmt on them; I did not rebuild after.
- **Not run:** viewer, demos, `mesh`, `editor-core`, clippy, gates, the rest of the slow set, and the suites at other ε. The tilted-cut run at mixed radii stopped on a fixture outside the session box, so tilted cuts were checked at radius 1 only.
- I saw nothing of the other review.
- (times removed)
