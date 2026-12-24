# Review report, PR 10376

**Verdict: NOT-MERGEABLE-AS-IS.** One layout of the shared edge drops a quarter of the face, and `certify_pair` then certifies cell pairs that cross. I found no whole body that is wrongly `Embedded`. The rest held up well.

I ran everything on the frozen head, with scratch rows and run-time breaks that are now removed.

## Findings

**MAJOR 1. A visit whose sector is more than a half turn loses part of the face, and a crossing is certified.**
`crates/topo/src/injective.rs:9633` (`parts_beside`), proof at `:9526-9533`. Sure, demonstrated at cell level.

- **The gap.** A visit that passes the rim by one use is cut to that use's side of the line. The doc says its sector lies there, because `convex` admits only a quadrant or a half. `convex` reads only the clips that survive. The visit's other edge meets the cut cell only at an end, so it is no clip, nothing refuses, and the rest of the sector is lost.
- **When.** The shared rim turns a corner at `V`: the face holds both the ruling and an arc at `V` twice, and fills all four quadrants. One visit is 90°, the other 270°. The 270° part keeps only its half beside the ruling.
- **Coverage row.** I read every way coordinate lines can meet at the end of a rim held twice: 4 rotations, both senses, 3 cell shapes, 312 cases. 264 were held and **48 lost a quadrant**. All 48 are this layout. Example parts for the cell `(±1e-3, 1±1e-3)`: `(-1e-3..0, 0.999..1)` and `(0..1e-3, 0.999..1.001)`. The quadrant `u<0, v>1` is in neither.
- **Wrong certificates.** The partner is a chord wall on the ruling that crosses the cylinder at `u = -0.02` and further round, above `V`. By direct geometry, **348 certified cell pairs really cross**. All 348 have the face's cell starting at the arc's line, `v = 1`.
- **The PR introduces it.** On the same pairs, the reading taken out gives 0, and parts by use alone gives 0. With parts by use alone, the coverage row loses nothing (24 refuse).
- **The doc blesses this case** at `:9543-9546` ("a boundary of each visit's part by the use that visit makes of it").
- **Reach.** I tried to build such a rim by Boolean, a keel up a bore's ruling and round an arc. Every route refused typed (`EdgeInFace`, `GermSectionOpenConic`, `CurvedPierceUnsupported`, `UnrecordedContact`). So I know of no body that reaches it. A partner transverse at the edge meets the face near `V` only on the ruling's line, so a body-level failure looks hard to make. The PR's own standard is the unit row at cell level, and this fails it.

**MINOR 1. A cell exactly one turn wide reads `Vacuous`, which certifies any pair.**
`injective.rs:9583-9585`, doc `:9524`. Sure at cell level; unreachable as far as I found.

- Take a full-turn wall with both uses on the ruling `a` and the cell `(a, a + TURN)`. Both lines are placed at the wrong end, both cuts are empty, and both parts are skipped.
- This happened at all 4000 bearings tried. With the reading taken out, each cell gives one part.
- The walk escapes because its root window (`turn_from`, `full_turn`) is an ulp wider than a turn. Those cells read `Local` and split.
- "A cut with no width is the cell wholly on the other side" is false here, and nothing states or tests the reliance on that ulp.
- Bodies looked fine. A drum with its seam at 40 chart angles gave 160 crossing parts, all `Crosses`, and all 40 good ones `Embedded`. The bored plate built at 14 more bearings. No body cell had an empty reading.

**MINOR 2. The PR body and tracker say no known Boolean brings a tied ruling that stops inside a cylinder's wall. The tree has one.**
`work/embedgate/a-cylinder-face-has-no-reading-of-two-tied-edges-on-one-ruling.md:74`. Sure, demonstrated.

- `slit_block` in `crates/sweep/tests/a_slit_tip_on_a_curved_face_reads_its_full_turn.rs:64` builds it as a union of two sides. It is `Embedded`, and a trace shows its cells going through `present_two_sides`.
- It is also `Embedded` without the reading, so it is no witness of need. It is still the body-level place to test a tip on a cylinder.
- It stayed buildable with a wedge notch at the tip, at four angles, each `Embedded` with the reading in or out.

**MINOR 3. "A part's boundary is its own visit's alone" is not what the code does when both ends of the rim are in the cell.**
`injective.rs:9650`. Sure of the mismatch, by inspection.

- Then the parts go by use and keep every other visit's edges, which the doc says would certify a crossing partner.
- I think it is sound for coordinate lines, but the doc gives no argument. No row covers it.

**NOTE 1. A side merged from two edges is not named.** `Zero::beside` (`:5278`) matches only `edges == [edge]`. A shared rim that runs on into a second shared edge on one line keeps the name's class and not its use's. Likely, by inspection.

**NOTE 2. Two full circles at one vertex on different axes (a torus) would both get `VertexKey::default()`** (`:1445`), so `corners` finds a corner at the null key. It then reads the wrong end, which I expect only refuses. Unsure.

**NOTE 3. The chart's own seam costs one more split at the root.** A full-turn root cell was one part and is now `Local`. I found no new refusal. Putting the exception back changed none of the unit rows, the plate row or the three quick slit-tip tests.

## The break table

Rerun on the three unit rows, `a_wall_on_both_sides…`, the plate row and the three quick slit-tip tests:

- **As the body says:** the reading left out (its slit-tip run hit my 55 s cap), parts by use alone, a visit left out (`every_visit…` alone), other visits' edges kept, both ends of a circle kept, and the wrong use named.
- **A side dropped:** both red two unit rows and no body row. Dropping the `plus: false` side reds `every_visit…` too, which the body omits.
- **The cell not cut:** I kept the skip of empty cuts and dropped only the narrowing. Nothing went red, so the rows guard the skip and not the cut.
- `a_wall_on_both_sides…` passes under every break, as disclosed.

**Topo fast set:** stopped at my 25-minute cap, 3699 of 5488 started and 12 real failures. All 12 also fail with the reading out, so none is its doing. I did not match them to the landing census.

## Ratings

- **Idiom and structure: 3/5.** Small named pieces, but the line placing and its error mapping are copied from `present_chart_in` (`:9572`, `:9773`).
- **Test quality: 4/5.** Must-refuse cases and a real break table. Missing: a second edge held twice at `V`, a cell with both ends, a whole-turn cell.
- **Honesty: 4/5.** Weak spots, unrun suites and rows that prove no need are all disclosed. The central proof has a false step, and one reach claim is wrong.

## Style

- **Q1, matters most (sure).** Visits at a vertex now have two readers, `present_plane`'s `sectors` and `parts_beside`, with PR 10411's `read_visits` coming. The plane one reads a visit's whole sector whatever its angle. The chart one does not, and that is MAJOR 1. The copies have already drifted.
- **Q2, matters most (sure).** The proof in `present_two_sides`' doc is longer than its code. Its key step rests on `convex`, which cannot see an edge that is no clip. Nothing enforces "the sector lies on that side".
- **Q4 (sure).** Two texts went stale. `Presentation::Sectors` is still "a plane face's parts" (`:5869`). `stuck` says "a plane's pieces: none's zero is a curve" (`:27577`), but a chart part could now hold one. I think that costs only splits.
- **Q7 (likely).** `VertexKey::default()` as "no vertex" is a convention that key-matching readers do not know. An `Option` or a separate end marker would say it.
- **Q7 (unsure).** Each part clones the whole `Boundary`, once a visit and again a use, in every cell.
- **Q5 (likely).** `crates/topo/README.md:736` still describes tied line edges and slits for planar faces only. The new reading has no line in the section that calls itself the argument.
- **Q3, Q6, Q8.** Exercised; nothing beyond the above.

## Not checked

The slow `a_boolean_through_the_apex…`; the other two ε; the rest of topo's fast set and all of sweep's; curved edges at the rim's end at unit level (only through the notched bodies); spheres, tori and splines; the new witness in the `lumps-meeting-four-sheets` row; clippy, rustdoc and the gates.
