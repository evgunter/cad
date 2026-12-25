You are a designer for the SHELL program of evgunter/cad, a B-rep CAD kernel in Rust. Read docs/prompts/designer.md in full before you start: it is binding. Then CLAUDE.md, docs/DESIGN.md (the principles above all), and O4 in crates/geom-brep/README.md, *Opened* and what comes before it.

THE PROBLEM. What solid is an opened shell at a corner of the opening, where two kept walls meet and end there differently, and which faces bound it there?

The setting. To shell a part is to hollow it to a wall of thickness t. It can be opened at chosen faces. O4 *Opened* says that an opened shell is the wall of the faces that are kept: those faces thickened by t along their inward normals, each ending on its own normals where it borders an opened face, "square". Ev approved that on PR 10226 (read its body and Ev's comments: `gh api repos/evgunter/cad/pulls/10226`, `gh api repos/evgunter/cad/issues/10226/comments`), having been told that where two walls lean differently there is a small step at the corner. O4 also has a sentence on that step: "Where two walls that lean differently meet at the rim, their ends stand at different heights, and a small face along the joint between the two closes the step."

An example. A 30 x 20 x 20 mm block, extruded, whose one long side bulges out in an arc. Open the flat side next to the bulge. The flat top and the bulged side are both kept, and meet along an arc edge that runs up to the opening. The top is at right angles to the opened face, so its wall ends in the opened face's plane. The bulged side meets the opened face at another angle, so its wall ends in a plane that leans, inwards or outwards by which way it bulges. The two ends have only the outer corner in common.

What was found when O4 was built. PR 10930 (branch shell/tangent-rim) builds square ends, with a flat step along a straight joint, and refuses where the joint is an arc. A follow-up that is not pushed made the step for arcs too, a cone where the old edge and the moved one are circles about one axis. Measured with it, each row one face opened, t = 1 and 2 mm (the bar at 4 mm too), and main being the old rule, a flat rim in the opened face:

| bodies | main opens | PR 10930 refuses of those | the follow-up refuses of those |
|---|---|---|---|
| the block, 7 bulges in and out | 74 | 20 | 0 |
| a round bar with a flat cut along it, at 10 to 150 degrees (90 is half round) | 108 | 20 | 0 |
| wedges of a cone, widening and narrowing, 3 angles | 48 | 24 | 24 |
| random extruded parts with arc sides | 1433 | not counted | 308 (132 of 149 parts run) |

- 304 of the 308 are a round side opened beside a wall for which the step along the joint would cut the flat wall's end in a curve that is no conic. The parts are plain plates.
- For a cone wedge the joint runs from a line to a hyperbola, which is no kind of surface that the kernel has.
- The solid depends on t with a jump. For the bar cut at 30 degrees, the leaning end stops reaching the joint at about t = 2.7 mm. Below that the step takes a bite out of the flat end, above it the end is whole.

What needs deciding, and why now. These are ordinary parts that main opens, so PR 10930 waits until they open. How they open is what the solid is there, and the text and the code have to agree on it. The question covers every corner of an opening between two kept walls: straight and curved edges, convex and re-entrant ones, walls that lean in, lean out or stand upright in any pair, and corners of an opening that joins several opened faces.

WHERE TO LOOK. O4; crates/topo/src/shell/rim.rs and square_end.rs on branch shell/tangent-rim (at a1524e28a8); crates/sweep/tests/shell_square_ends.rs there; work/shell/a-wall-does-not-end-square-at-an-opening.md and work/shell/a-wedge-of-a-cone-or-of-a-balls-zone-does-not-open-at-its-flat-top.md on that branch; PR 10226. How the kernel finds the closed shell's corner (O4 *Closed*) bears on what two walls are where they meet.

HOW TO WORK. Work alone. Read with `git show origin/<branch>:<path>` in /home/user/cad, and change nothing there: no checkout, no commit, no build. Fetch branches by name if one is missing. If you want to compute something, do it in Python in your own directory, which your prompt names. Do not read anything on an `analysis/` or a `shell/review-*` branch, docs/DESIGN-FORK-LOG.md, work/shell/log.md, or another agent's files or transcript. Post nothing on GitHub. Work a few corners out by hand or by number, so that the report says what a user would see on the block, the bar at two cuts, a cup whose neighbouring walls lean by different angles, and one re-entrant corner.

YOUR REPORT is your final message, at most 150 lines, in the form that docs/prompts/designer.md section 5 asks for. Do not name your own model. End with your token totals if you can read them, and the start and end time in UTC.
