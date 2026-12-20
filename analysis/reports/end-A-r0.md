# Fork "end" — designer A's report

## Recommendation (`likely`)

**One rule for every reader of an edge against an object: only the end rule gives an end a meeting. The end's vertex receives that meeting and its record must agree. The record is never a reason to give the end a root or a window the rule did not.**

Terms: a *span* is an edge's carrier over its parameter interval. The *band* reads a length up to ε as zero and one between ε and Kε as undecided (the gap). The *end rule* (`Span::place_root`) gives a root to an end where the root's chord to the end decides zero, or where a *run* (the carrier's arc from root to end) is everywhere decided on the object; otherwise a chord in the gap escalates. The *vertex's record* is topo's own decision that the end's vertex lies on the object.

The reason: Ev approved exactly this on PR 7887 ("otherwise a chord in the band's gap escalates"). That PR's body records that the designers rejected "an end that owns its whole chord ball". DESIGN `[verdicts.closeness]` says no decision is inferred from two others. "Root in band of the vertex" plus "vertex on the plane" is such an inference.

The three readers are three different things, not one question:

1. **`classify::edge_roots`' window path, with `curve_face::window_at_an_end`: delete.** It is the one true second statement. It gives a window the rule refused to a vertex by the record alone.
2. **`reduce::end_owned_tangencies`: dissolve.** Its window half is the same second statement; delete it. Its joined-touch half is a second translation of a run-joined end into a face event, beside the face reading's. Measured: it is no longer needed (below). Its certificate (the conic's belly within the band's zero) is already the pose's decision (`curve_face_pose_belly_graze` in `curve_face::pose::plane_conic`). If the run certificate needs it, it belongs there as the conic × plane closed form.
3. **`factored_crossing::plane_reads`:** the line arm is not a second statement. A line's offset from a plane is affine, so its two vertex sides are the complete reading of the cell. Keep it, stated once for its three sites (below). The conic arm un-says the rule through `curve_face::own_place`. It should take a joined end as the end's, checked against `ends`.

## Premise check

- **"Each is reached only on what the run certificate did not certify" is half true.** It holds for classify's window path and the window half of `end_owned_tangencies`. It is false for the joined-touch half of `end_owned_tangencies`, which acts exactly on what the certificate did certify (`OnSpan::Joined`). It is false for the line arm, which never reads `cross`'s end verdict: it drops inside roots whenever the vertices do not straddle.
- **The rows are stale against the tree in three places.** `plane_reads` no longer "drops" a joined root: since PR 7920's fix pass it re-reads it at its own place with no run (`own_place`), so a conic's joined root becomes an inside crossing. `window_at_an_end` moved into geom-brep as a `pub fn` (PR 9249, 2026-12-14) and now accepts only the plane-crossing door; the classify row's spline-composite half is gone. `edge_roots`' joined arm checks that end's own record and refuses a mismatch as `Contradiction`.
- **PR 9591's three-valued run reading is on the ConicTorus and ConicQuadric doors only.** The plane-crossing door, which all three readers read, still treats an uncertified run as not joined (`three_ways` in `cross`).
- **What the issue is evidence of.** `cross` reads the carrier's own end. The vertex's record is a second reading of "is this end on the object", taken at a point up to ε away. Nothing states how the two combine, so each reader combines them by hand. I count five ways: the face reading's guard (`run_clear_of_boundary`) or the stretch reading; the planar lane's belly; `own_place` (the bisector conic arm and `covered_posture`); classify's record check; taking it as the end's outright. The README's implemented list enumerates them as if that were the design.

## What I measured

Instrumented a scratch copy at 12dd46912b with a marker at each site and a switch that turns each reader off (tracked tree untouched).
- topo unit tests (4707 run; 5 failed, all filed main reds in `work/green`): no test reaches classify's window path. `end_owned_tangencies` sets aside no window (one row hands it a fabricated window, which it keeps). Its joined-touch half is reached only by its own unit row. `plane_reads`' joined arm and its line drop of an inside root are reached by no test.
- sweep, the 43 crescent and closed-conic rows: the joined-touch half fires in 3 rows (468 hits), `short_arcs_at_a_crescents_tip` among them. **With each reader switched off in turn, all 43 pass.** The doc on `planar_lane_rows::a_dip_within_the_band_in_the_gap_is_each_ends_touch` says the crescent's union refuses without the set-aside; that is stale (likely from before the stretch reading, PR 8039).
- sweep, full baseline: only about 430 of 4540 tests ran before I stopped it. In those, `plane_reads` saw 1196 chord `End` meetings, each at an end whose `plane_side` read `Zero`; the two instruments agreed every time, and there was no joined root and no line drop.
- Not measured: the rest of sweep, the other crates, and a full run of either suite with the readers off.

## Final states

**A (recommended): the rule decides, the record receives.** One translation, written once where `cross`'s consumers hold vertices: a meeting `cross` gives an end (`OnSpan::End` or `Joined`) is that vertex's. A vertex decided off the object under it is a contradiction and fails loud. What a run is to a trim is the stretch reading's alone. Classify's window path and `window_at_an_end` go. `end_owned_tangencies` goes. On a plane, an end's touch is the vertex's (`span_verdict` already says so whichever way the trim reads: `FaceMeeting::TouchOnFace(None) if planar => at_end`). `plane_reads`' conic arm takes a joined end as the end's.
- Makes true: no reader can absorb a root the rule refused; `Span`'s doc ("the one statement of what an end owns, which every reading ... reads") becomes true.
- Leaves possible: on the plane door an uncertified run still reads as not joined (the open gap-band half of the P0 row, not this fork's).
- Consequence: a body whose vertex reads on the plane while its carrier's end reads in the gap now refuses typed where it used to build. No row I ran is such a body.
- Reversible: yes; each reader is local.

**B: the record decides at a recorded end.** Adds a clause to the end rule: a root or window in band of an end whose vertex is recorded on the object is that end's. Changes Ev-approved text (PR 7887) to the alternative that fork rejected. Lets a dip up to Kε deep beside a recorded vertex pass unread. It refuses less; that is its only merit.

**C: leave the three, each stated at its site.** B in substance, said three times with three premises. Loses to B on `[one-way]` and to A on the rule.

**D: every lane through `cross`, lines too.** The general form, but worse for lines. A line with one vertex on the plane and the other decided off is fully read by those two sides. DESIGN's census clause reads "the cells themselves, never ... the infinite lines or planes they lie on".

**The line closed form.** "A line's vertex sides decide its posture against a plane; `cross` is read only for the root under a straddle, and anything but one inside root there is a contradiction." Written three times: the planar lane's line arm, classify's line `continue`, and `plane_reads`. Should be one function. It is the end rule's run certificate in closed form, since the run's greatest offset is the end's.

**Worked example (classify).** A conic edge whose vertex V is recorded on the split plane dips 4ε across the plane beside V and returns: two roots within the band of each other, a tangency window at V's end. Today the window is V's and nothing is inserted, though whether a 4ε dip pierces is undecided. Under A the split refuses `CrossingEscalated`, naming the window. At a 0.5ε dip the run certifies, `cross` answers the joined end, and it is V's both today and under A.

## Ratified text and provenance

- The end rule (`its chord to the end in the band's`): README C5, aece98e459, PR 7887. Agent-written; Ev approved "sounds good!". No change. A applies it.
- The README's per-reader list ("the planar lane sets a joined touch aside by its own tangency reading; the covered posture and the bisector planes read the root at its own place; the split plane takes the end by that end's vertex's record"): 3318e3d1dc, PR 7920 fix pass 1. Agent-written and not put to Ev. Change to the one translation above.
- U4 spec, U4c ("a window ... that reaches an end whose vertex reads on the face is that end's", `bool_plane_end_tangency`): 47ac0e6d3c and 017c37c316, written by the implementing lane on 2026-11-30. Delete with the reader.

## Is this Ev's?

No, in my reading. A sits inside PR 7887's ruling and changes only agent-written text. B is the answer Ev's approval already set aside. If one question is put: "Where a vertex is decided on a plane and its edge's carrier end reads in the band's gap, does the edge reading refuse (A), or does the vertex's record own the roots beside it (B)?"

## Confidence

sure: classify's window path contradicts the README clause as approved. sure: `own_place` makes `plane_reads`' conic arm answer the opposite of its own line arm for one configuration (end on the plane, run on the plane, root inside). sure: the 43 crescent rows pass with the joined-touch set-aside off. likely: the recommendation; the line arm is the cell's closed form and should stay; the window half of `end_owned_tangencies` is reached only where the vertex and the carrier's end read differently within ε, or where the run's piece walk fails near its threshold. unsure: the joined-touch half may drop a graze the face reading would record; `covered_posture`'s use of `own_place` should go the same way.

## Defects off the question

- `edge_roots`' window path is keyed on either end's record (`recorded = ends_recorded.0 || ends_recorded.1`), not the window's own end (moot under A).
- `end_owned_tangencies::dips_in_band` re-decides the pose's belly under a second predicate name (`bool_plane_end_tangency` against `curve_face_pose_belly_graze`).
- The face reading reads the trim under an end touch's arc on a plane face, though both answers are the same event (`at_end`), and it can refuse on that read.
- `Span`'s module doc claims one statement while `curve_face::window_at_an_end`, public in the same crate, makes another.
- The doc on `a_dip_within_the_band_in_the_gap_is_each_ends_touch` names a red that no longer occurs.
