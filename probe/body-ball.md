**A curved body unites again with its own copy moved by less than a tolerance.** A ball and its copy half an ε along `y` refused `ShellWitnessExhausted`, and main has been red for it: `sweep curved_copy_against_itself::a_copy_moved_within_or_past_the_band_builds_right_or_refuses`. Main pins that row at its red reading since `0f79617d91`, so the nightly counts it as passed; the pin comes off here. Closes `boxfinish/a-ball-and-its-copy-moved-within-the-band-exhaust-their-shell-witness-since-pr-11872`.

## What was wrong

Two merges, one kind of fault. Two curved things that lie within ε of each other turn from each other by the move over the radius that they bend at. Read that turn farther out than they bend, and it says more than ε.

**PR 11872, at a line.** Where a shell has no point off the other solid, the side that each of its faces takes beside an edge is asked. It was read over the whole length of the edge. A ball's meridian is `π` long and its radius is 1. The red row's reading, printed:

| | arm | reading | says |
|---|---|---|---|
| before | the line's length, 3.142 | 1.571 ε | in band, and the question ends there |
| now | the bend, 1 | 0.500 ε | along the boundary, and the shells are asked whether they coincide |

`git bisect` by the red row: `54ac6a5f55e` (11872's merge) fails 6 of 6, and its parent passes 6 of 6.

**PR 11935, at a cap.** Whether two caps share area was asked of their rims alone. A corner of two arcs reads their turn over their whole reach, up to the diameter, so the caps of a rod half an ε apart read 1.0 ε, in band. The first fault hid it.

## The cure

1. **A side beside a line is read no farther out than the faces bend** (`boolean::join`, `within_its_bend`): the line's extent, or where that is less the radius that the line bends at or the least that the face does there, and against each sheet of the other solid no farther than that sheet's own face bends. Only a face that holds the point bounds it. The line's own bend counts because a rod's cap is flat and its rim is not.
2. **A point well inside two flat faces of one carrier shows that they share area** (`boolean::overlap`, `within_both`), and it is asked first. *Inside* is past the band of every loop, rings among them. Where neither face's point shows it, the outlines are read as before, and where they refuse, a search for a point that was left open stands on the record.
3. **That two regions share area is one answer on the record** (`OverlapRead::SharesArea`), whichever reading showed it. None of the readings stays, and neither does one left open ahead of the answer: a point of shared area settles the question for every member of a box, as an item that holds does in `geom_core::ladder::climb_any`.

`region_meeting` has three callers, and all of them ask `at_least(..)`, so the answer is the same one sooner: `shell_witness::covers`, `Holdings::read` and `descent::met_by`. That the two faces lie on one carrier is each caller's verdict, and is not asked again. A face with a loop that is a point is read alike in either order: where a point shows shared area both answer, and otherwise both refuse.

**What the bend can take away.** It is the least of any direction, where the reading turns by the one across the line, and a torus's is its least anywhere. So a side that shows only farther out is not read, and its line passes. The site says so, and the torus's has a row (below).

**Who else takes the faces near a point for the faces at it** (`near().holding(q)`): the two readers in `solid_contain.rs`, which ask each face in turn whether it holds the point, and `sheets_at`, which places the point in each. None goes on from nearness alone.

## Measured

**Copies moved by part of a tolerance.** Nine curved bodies, each against its copy moved by 0 to 3 ε along `x`, `y`, `z` and a diagonal, four operations. Against `654cfd53fab`, before 11872 and 11935:

| | operations | lost | changed otherwise |
|---|---|---|---|
| main before this | 864 | 166, all under ε | 0 |
| with the first cure alone | 864 | 60, all at a flat cap | 0 |
| with both, at this head | 864, and 192 of a block and a loft | 0 | 0 |

**Copies turned by a hair**, about three axes, so that a point 3 out moves by 0.3 to 100 ε: a rod, one 30 times as long as its radius, a cone, a needle, a frustum, a torus, a thin torus and a block, 576 operations. Two are lost: the differences of the torus turned by `ε/3` about `z`, whose union and intersection refused before 11872 too, in band. The cause is the corner's lever, one order down, and is filed with this pose (below). Six operations on the torus turned by `ε/3`, which refused in band, refuse `ShellWitnessExhausted` now. Nothing else differs. Turned so that the ends pass 3 ε, no curved body answers at all, then or now, so none reads as one with a copy that crosses it.

**The drawn families of 11872 and 11935**, each result met with both of its operands again, at the default ε against main at `86f1b6dd82`. Each output is the same line for line, but for keys:

| set | operations | newly built | lost | changed |
|---|---|---|---|---|
| flush | 19,248 | 0 | 0 | 0 |
| flush, round tools | 13,332 | 0 | 0 | 0 |
| corners | 16,276 | 0 | 0 | 0 |
| round | 14,628 | 0 | 0 | 0 |
| two | 13,236 | 0 | 0 | 0 |
| holes | 19,197 | 0 | 0 | 0 |

No built volume is wrong. The reviewed head ran twice as many documents of each against the main of its day, 209,024 operations, and differed in none.

## What is left

- `pointlink/an-arcs-turn-at-a-corner-is-read-over-its-whole-reach` (P1, new): the corner itself, with its callers.
- `nearcopy/a-lofted-cylinder-refuses-against-its-exact-copy` (P1, new): a lofted cylinder refuses all four operations against its exact copy, and did before 11872.
- `nearcopy/a-spline-sheet-caps-no-arm-of-a-side-read-beside-a-line` (P2, new): a spline face bounds no reading.
- `nearcopy/a-toruss-bend-is-its-least-anywhere-where-a-side-is-read-beside-a-line` (P3, new): on a nearly horn-shaped torus the arm is next to nothing all round.
- `nearcopy/halves-of-some-tori-refuse-their-own-exact-copy` (P1, new): a half of a thin torus, or of a nearly spindle one, refuses all four operations against its exact copy. PR 12141 wrote that into the row that closes here. This cure does not reach it.

## Tests

The red row passes again, its pin off.

| row | what it holds |
|---|---|
| `a_ball_and_a_rod_moved_by_half_the_band_are_one_with_their_copies` | the least of it, in the fast set |
| `a_curved_body_moved_by_less_than_the_band_is_one_with_its_copy` | nine curved bodies at 0.3, 0.5 and 0.9 ε four ways, and a slender cone and a thin torus at 0.5 ε, by volume (slow) |
| `a_rod_turned_by_part_of_the_band_is_one_with_its_copy` | a rod leaned by `ε/3` about its middle: the cap within its rim's bend |
| `a_disc_and_its_near_copy_are_read_over_a_box_as_at_its_members` | whole records, the move a box within ε, and both radii a box of ±1e-6 half an ε apart (slow) |
| `a_disc_covers_its_copy_moved_by_part_of_the_band` | the caps, at `covers` |
| `a_point_in_the_hole_of_another_face_shows_no_area` | a square that fills a plate's hole, stops short of it, stops ε short (left open), and passes it |
| `a_shared_area_is_one_answer_over_a_box_as_at_its_members` | a box over which no point shows the area and some members have one |
| `cones_aimed_at_a_cubes_edges_bound_no_side_of_it` | the review's first pose: four cones, clear of both solids, each axis through the middle of an edge. All six ordered operations, by volume (slow) |
| `a_cone_that_slides_past_a_lines_box_leaves_its_side_as_it_was` | its second: the cones slide along their axes, and what is read of the shells is one record over the box and at its members (slow) |
| `a_cone_whose_axis_passes_the_point_bounds_no_side_there` | the same at the reader |
| `a_flat_face_and_a_curved_one_are_read_within_the_curved_ones_bend` | two faces that bend apart, the curved one the shell's own and then the other's |
| `a_face_with_a_point_drawn_in_it_is_read_alike_in_either_order` | both orders, and a point inside by 2 ε, which shows nothing |
| `a_point_left_open_over_a_box_stands_where_the_outlines_refuse` | the search left open, at a box |

`shared_run_rows::an_outline_a_few_eps_inside_another_is_unread`, which is main's, is renamed and reads what is true now: the two share area.

Faults, one at a time, on the rows of the shells, the holdings and the overlaps:

| fault | read on | red |
|---|---|---|
| every face near the point bounds the arm (the review's MAJOR) | the head | the reader's row with the cone's axis |
| a sheet's own bend left out | `20ad55bfc2` | the row of two faces that bend apart |
| a side read over the line's length | `607e27ea42` | the least row, at the ball |
| no point inside is asked for | `607e27ea42` | the caps' row; and the least row, at the rod, which moves along `z` since |
| the readings of a shared area stay on the record | `607e27ea42` | the row over a box |

Still to run: the line's own bend left out, the shell's own left out, the open search dropped, a point inside by 2 ε taken for one well inside, and the sense asked of the first face alone. Each has the row that is meant for it.

## The review

A full review at `4e15201d4c` found one MAJOR: every face whose box holds the point bounded the arm, so a cone that touches neither solid could take it to nothing by its axis alone, and an intersection that main builds refused. The bound comes from the faces that hold the point now. Its minors are taken too: the two orders, the open search, and rows for the two faults that had none.

## Checks

The head is `15646cec2a`. It holds main at `86f1b6dd82`.

| check | on | result |
|---|---|---|
| fast sets of `geom-brep`, `topo` and `sweep`, default ε (hosted) | `20ad55bfc2` | 16,526 run, 1 red, main's row above, mended since |
| fast sets of `editor-core`, `viewer`, `step-import`, `step-export`, `verbs`, `mesh`, `pncad` and `geom-core`, default ε (hosted) | `20ad55bfc2` | 8,983 run, all pass |
| every row of `topo`, `sweep` and `geom-brep` about an elliptic or a leaned wall, slow ones too (hosted) | `20ad55bfc2` | 281 run, all pass |
| rows of the shells, holdings, overlaps, joins and copies, slow ones too (this box) | the head | 337 run, 1 red: `production_reads_an_edges_curve_only_through_the_view`, red in main's nightly too, on two lines this diff does not touch |
| clippy on `topo` and `sweep`, all targets and features; the gates; `work.py lint` | the head | clean |
| clippy on `geom-brep`, `editor-core` and `viewer`, and the doc gate | `56314d6529` | clean |

After `20ad55bfc2` the code changes by one reading, the line's own bend; the rest is rows, docs and one comment.

Before the review, at `607e27ea42`, the slow rows by name and every slow row that pins a record (4,653 run) showed 21 reds, each red on main too, the 8 of `editor-core` on the same numbers. Not run on this head yet: those slow rows, and the fast sets at ε 1e-6 and at the least ε.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWUvZedJgQzGxbpgbaf
