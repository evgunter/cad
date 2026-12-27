**A lump whose parts touch along a line now builds on a plate, and cut out of one.** The floor between the parts came out as one face whose two outlines meet, which no body may have, so the operation refused.

Take a square frame with a square plug in its hole, whose four corners reach the middles of the hole's sides. Unite the two, and stand them on a plate. The plate's top is then five faces: one round about the frame, and a triangle in each corner of the hole. The kernel made it two, one of them between the hole's outline and the plug's.

One touch was enough to refuse. The floor is one region still then, whose outline passes the point twice.

A plug that is set into a pocket already on the plate built before, since the join itself divides the floor there. So this is about lumps whose parts are united first, and about cutting them out.

## The change

After the result's edges are parted, the touches of each planar face's outlines are taken one by one (`crates/topo/src/boolean/loop_touch.rs`). A touch is named by a contact that the operand already recorded, or is a corner that two outlines share. Nothing is searched for by position.

- **Between two outlines**, the touch joins them into one.
- **Within one outline**, it divides the face, if the face falls apart there. That is when both halves of the outline run round a region. An outline that only touches itself is left as it is, with its record, and so is a slit, which bounds no area.
- **A corner on the middle of an edge** divides that edge first.
- **Holes of the divided face** go to the piece that they are in.
- **The names follow.** A piece of a divided floor is named by the walls that it borders, and those are found by the edges that the floor lost. Where a touch divides such an edge, its halves are found too.
- **Where several corners lie at one point**, the order of the edges round the point says which two belong together, and not the order in which the contacts were recorded.

Where a cut leaves two bodies of material that meet only along the line, each gets its own corner there, and pieces that hang together nowhere else become solids of their own.

No answer changes for a face whose outlines do not touch.

**Where it cannot be decided which way half an outline runs**, the face is left as it is, which is what the kernel ships today. The open question stays on the record, so a range of a parameter whose values go either way is not certified by it (`boolean::loop_touch::rows`). None of the 1,200 drawn lumps below comes to it, at any tolerance. So there is no body to show for that way beyond the row's.

**One face changes that built before.** Where a cube and a tilted box touch at one point, a slab against that point has a side of two regions that meet there alone. It was one face with a contact on record. It is two faces with one corner now, by the rule that a face is one region (`vertex_on_edge_records::a_split_at_the_crossing_records_its_vertex_on_the_other_edge`, rewritten).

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

Every volume is the sum of the sections' areas times the height, within 1e-7, and every result is valid on its own records. On the base, stood on the plate and cut from it whole, every plug with 1 to 4 touches refused, as did a wedge or a corner on a side. Nothing that was measured there is lost. Another 300 lumps at 1e-6 and at 1.37e-12 say the same, but for one round plug set into a pocket at 1e-6, whose second cut refuses in the band, in both orders. Read with the records shuffled, two ways, the 600 give the same answers (read before the slit's rule and the last merges).

## What stays refused

- **Parts that touch corner to corner, cut from a plate** (`LineWedges`, `EdgeInFace`). They refuse before this step is asked, and have a row already (`a-difference-whose-partner-ends-inside-a-slit-overlaps-its-wedges`), which gets these documents. They build where they stand on the plate.
- **A round part that touches a flat one**, united first or cut out: 73 of 73 refuse, and united first they refuse on the base as well. Set into a pocket on the plate, all 73 build, as they do without this. It has a new P1 row, `a-round-boss-that-touches-a-wall-of-its-pocket-along-a-line-refuses`.
- **A round floor builds** with 0 to 4 touches, united and subtracted, except where a touch lies on the floor's own seam (`VertexReadTwice`). That is in the same row.

## Tests

- `sweep`, `a_face_whose_loops_touch_is_divided_there`: seven lumps on a plate, cut from it and through it, square and turned, with volumes, regions, solids and a second cut; a plug put into a pocket and cut beside one; a plate's holes among the regions, the one row in the fast set; the records read from each place in their list, with three outlines at one point among the lumps; and a plug that slides along the sides it touches over a box, whose verdicts are each member's. A box that leaves the side at some members is not built.
- `editor-core`, `a_floor_a_plug_divides_names_each_region`: a document in which each of the five regions has a name of its own, in one table for all six orders of the members.
- `topo`, `boolean::loop_touch::rows`: a box whose members come apart or do not is left open.

Planted faults, each against the `sweep` rows: without the step four of five go red (setting a plug into a pocket builds without it); without moving the holes, the holes' row; with the first two corners in place of the two that belong together, the row of the records' order; dividing at every touch, four. **One fault turns no row red**: a corner that comes apart hands its contacts to both halves, and no lump was found that shows it.

## Checks

The head is `61036aa1f42`, on PR 11874's `3b05bea2587`, with main merged at `b8e0a5103c5`.

- **One row is red, and it is PR 11874's**: `step-import`, `an_imported_solid_resting_on_itself_is_parted_as_the_one_that_was_built`. This change is not asked there. It goes with that PR's next head.
- Hosted, the fast tests of `geom-brep`, `topo`, `sweep`, `editor-core`, `mesh`, `verbs`, `step-export`, `step-import` and `stl`. At 1e-6, 20,494 of 20,495, that row the red one ([run](https://github.com/evgunter/cad/actions/runs/52170939594)). At 1.37e-12, 20,492 of 20,495 ([run](https://github.com/evgunter/cad/actions/runs/52174795690)): that row, a row of main's (`main-red-a-parallel-near-the-pole-winds-at-the-least-eps`), and this PR's own `topo` row, whose fixture did not build and which is changed since. At 1e-9, 20,493 of 20,495 a few commits earlier ([run](https://github.com/evgunter/cad/actions/runs/52166660808)): that row, and the one rewritten above.
- Local: the new rows at the three tolerances, the workspace check, clippy on `topo`, `sweep` and `editor-core`, the doc gate, the gates and `work.py lint`.
- Local, slow rows of `editor-core` near the change, by name (`parted`, `keel`, `split_`, `union_borders`, `flush_names`): red are two of `emit_union_borders` and three of `m10_bulge_interval`, all filed as main's. The rest of the slow set was not run.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWUUT2ArBPwEbJ4dDZ8
