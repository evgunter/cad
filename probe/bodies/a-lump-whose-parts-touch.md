**A lump whose parts touch along a line now builds on a plate, and as a body cut out of one.** The floor between the parts came out as one face whose two outlines meet, which no body may have, so the operation refused.

**Cut out whole in a document, it still gives no part**: the body builds, and its names refuse (`Naming(SharedRim)`). That is older than this change: main refuses the same for a lump cut out as a closed void ([run](https://github.com/evgunter/cad/actions/runs/52211645903)). It has a new P1 row, `a-lump-whose-parts-touch-has-no-names-once-it-is-cut-out`. Cut out one part at a time, the names hold.

Take a square frame with a square plug in its hole, whose four corners reach the middles of the hole's sides. Unite the two, and stand them on a plate. The plate's top is then five faces: one round about the frame, and a triangle in each corner of the hole. The kernel made it two, one of them between the hole's outline and the plug's.

One touch was enough to refuse. The floor is one region still then, whose outline passes the point twice.

A plug that is set into a pocket already on the plate built before, since the join itself divides the floor there. So this is about lumps whose parts are united first, and about cutting them out.

## The change

After the result's edges are parted, each planar face on which **two** outlines touch has its touches taken one by one (`crates/topo/src/boolean/loop_touch.rs`). A touch is named by a contact that the operand already recorded, or is a corner that two outlines share. Nothing is searched for by position.

- **Between two outlines**, the touch joins them into one.
- **Within one outline**, it divides the face, if the face falls apart there. That is when both halves of the outline run round a region. Where it does not fall apart, it is left as it is, with its record.
- **A corner on the middle of an edge** divides that edge first.
- **Holes of the divided face** go to the piece that they are in.
- **The names follow.** A piece of a divided floor is named by the walls that it borders, and those are found by the edges that the floor lost. Where a touch divides such an edge, its halves are found too.
- **Where several corners lie at one point**, the order of the edges round the point says which two belong together, and not the order in which the contacts were recorded.

Where a cut leaves two bodies of material that meet only along the line, each gets its own corner there, and pieces that hang together nowhere else become solids of their own.

**A face with one outline, which touches itself, is not asked.** Main builds such bodies, and its readers take them as they are. So nothing that built before changes. What is left is that the same region can be one face or two, by how it was built. The README says so beside the rule, with a P1 row (`a-face-that-falls-apart-where-its-loop-touches-itself-passes-the-gate`).

An earlier form of this change divided those faces too. Of the 66 operations in main's `a_boolean_where_a_face_touches_itself`, it gained 11 and lost 13. The row holds the table, and names the two readers that have to come first.

**What a touch does when it cannot be settled**, for every place where a reading can fail:

- **The edge has no single place for the corner**, as where another corner rests at the same point of it: the touch is left as it is, and asked again after the next one is settled.
- **A question inside the tolerance**, as which way half an outline runs: the touch is left as it is. The question stays open on the record, so a range of a parameter whose values go either way is not certified by it (`boolean::loop_touch::rows`).
- **A defect**, or anything that goes wrong once two corners are being joined: the operation refuses.

An edge is divided on a copy of the body, which is taken on only where the touch comes to something. A copy that is dropped takes its contacts with it. Its verdicts stay on the log, alike over a range and at each value of it.

## What was measured

600 lumps drawn at random, at 1e-9: turned, moved, off the axes, a third of the plates with a hole of their own. Each lump stands on a plate in both operand orders, is cut from it and through it, gets a lid, and has its parts added to a pocket and cut out one at a time: nine operations. A second operation then cuts each result across.

| the lump | drawn | operations that build | second cuts that build |
|---|---|---|---|
| plug in a frame, 0 touches | 8 | 72 of 72 | 72 of 72 |
| 1 touch | 30 | 270 of 270 | 270 of 270 |
| 2 touches | 51 | 459 of 459 | 459 of 459 |
| 3 touches | 31 | 279 of 279 | 279 of 279 |
| 4 touches | 13 | 117 of 117 | 117 of 117 |
| a wedge on a side of the hole | 49 | 441 of 441 | 441 of 441 |
| two bosses, a corner on a side | 65 | 585 of 585 | 585 of 585 |
| two bosses, corner to corner | 23 | 115 of 207 | 115 of 115 |
| two or three wedges with one edge in common, or a corner in the hole's corner | 134 | 670 of 1,206 | 670 of 670 |
| two wedges at one point of a side | 35 | 175 of 315 | 175 of 175 |
| a round plug on one side | 73 | 146 of 584 | 146 of 146 |

Every volume is the sum of the sections' areas times the height, within 1e-7, and every result is valid on its own records. On the base, stood on the plate and cut from it whole, every plug with 1 to 4 touches refused, as did a wedge or a corner on a side. Another 300 lumps at 1e-6 and at 1.37e-12 say the same.

**What built before still builds.** Counts against main are of a build of main at `d2d914e4809`. Counts against "the step off" are of this branch with the step switched off.

| | against | |
|---|---|---|
| the 66 operations of `a_boolean_where_a_face_touches_itself` | main | the same, line for line |
| 2,000 drawn documents of boxes and wedges (`subst_hunt six`) | main | 1,938 the same. In the other 62 main does not build the first operand, and here it builds; no volume is wrong |
| 1,800 seeds of six flat families of self-touching faces | the step off | the same |
| 603 lumps with 2 to 4 prongs that meet at one point of an edge, eight operations each, at 1e-9 | the step off | the same |
| the same family, 300 seeds at 1e-6 and at 1.37e-12, on the wider form | the step off | the same |

63 more such lumps, with the prongs in a frame, all stand on the plate and take a lid. With the step off, each one tried is refused.

## What stays refused

- **Parts that touch corner to corner, cut from a plate** (`LineWedges`, `EdgeInFace`). They refuse before this step is asked, and have a row already (`a-difference-whose-partner-ends-inside-a-slit-overlaps-its-wedges`), which gets these documents. They build where they stand on the plate.
- **A round part that touches a flat one**, united first: 73 of 73 refuse, as on the base. Set into a pocket on the plate, all 73 build, as they do without this. It has a new P1 row, `a-round-boss-that-touches-a-wall-of-its-pocket-along-a-line-refuses`. Cut out, it leaves material that runs out to nothing at the line, and waits for `a-material-crescent-tangent-line-builds-two-coincident-cusp-edges`, which gets these poses.
- **Curved frames.** Where a corner touches a side that is an arc, or the parts have arcs, some refuse `JoinedTouchUnsettled` or `RingHomingAmbiguous`. In the 150 that the review compared, all of these refuse on the base too, and many others that refused there build.
- **A round floor builds** with 0 to 4 touches, united and subtracted, except where a touch lies on the floor's own seam (`VertexReadTwice`). That is in the same row.

## Tests

- `sweep`, `a_face_whose_loops_touch_is_divided_there`:
  - nine lumps on a plate, cut from it and through it, square and turned, with volumes, regions, solids and a second cut. One has a plug across a mouth, whose ring closes round a piece of the floor. One has a plug that touches both itself and the frame: its floor is divided at both;
  - prongs that meet at one point of an edge, one to three of them, in a frame and on an arm, each part once last. In the frame the records are read from twelve places in their list;
  - a plug put into a pocket, and cut beside one; a plate's holes among the regions; a ridge that rests on the floor in each region, and is recorded on it;
  - over a range: a plug that slides along the sides it touches, and two prongs that slide together, verdict for verdict against three values. In a frame the prongs leave 8 readings open that no value leaves, before this step is asked. That has a P1 row, and the test pins it.
- `editor-core`, `a_floor_a_plug_divides_names_each_region`: a document in which each of the five regions has a name of its own, in one table for all six orders of the members.
- `topo`, `boolean::loop_touch::rows`: a range whose values come apart or do not is left open.

Planted faults, against the `sweep` rows. Red: the step off; a ring that closes round a piece not divided; contacts of a divided face not read again; only the first touch of a face taken; the holes not moved; the first two corners in place of the two that belong together. **One line has no row that sees it**: a touch that stood is read again after the next one is settled. It stays, since its answer was of outlines that are no longer there. Two lines that nothing showed are gone.

`topo` built only with its test feature at the head that was reviewed. It builds without it now, and no check of ours asks that.

## Checks

The head is `e80e996d216d41756ff993c3cf84dc83c833a201`, with main merged at `d4928e6fa28`.

- Hosted, on that head, the fast tests of `geom-brep`, `topo`, `sweep`, `editor-core`, `mesh`, `verbs`, `step-export`, `step-import` and `stl`: 20,809 of 20,809 at 1e-9 ([run](https://github.com/evgunter/cad/actions/runs/52244867386)) and at 1e-6 ([run](https://github.com/evgunter/cad/actions/runs/52244881022)). At 1.37e-12, one merge of main earlier (`4d1aed41b72`), 20,730 of 20,731 ([run](https://github.com/evgunter/cad/actions/runs/52239665045)): the red one, `large_turned_balls_are_read_at_their_own_radius`, is main's and filed.
- The counts above are of the form at `0b86f634590`. What changed since is main, comments and row times.
- Local, on that head: the workspace check, clippy with all targets on `topo`, `sweep` and `editor-core`, the doc gate, every gate and `work.py lint`; `topo` checked without its test feature; the new rows and `a_boolean_where_a_face_touches_itself` at 1e-9, the new rows at 1e-6 and 1.37e-12 too.
- The slow sets were not run whole.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWUUT2ArBPwEbJ4dDZ8
