**A half ball on a rod, turned off the coordinate axes, was refused at every width.** It now certifies in one leaf.

## What was wrong

Tier 3 places each pole of the ball against the edges of a face. The pole stands on the axis of the ball's rim. In a turned frame doubles put it a rounding off that axis: 6.1e-17 m here, printed. So `f64` named the nearest point of the rim by the angle of that rounding and read it against the edge's two ends. The box holds the axis, where every point of the rim is as near, and read one distance. Both answered that the pole is off the edge, with different records and nothing open, so the leaf was refused and never split.

## What changes

**One question for both readers.** `place_on_boundary` places a pole or an apex against a face's edges, and `walk_loop` asks which singular points a loop runs through. The second now asks through the first. Whether a point is on an edge is one candidate of a search (`EDGES_THROUGH`, over `k_stats::read_candidate`): an edge whose nearest point is had in closed form leaves nothing on the record where the point is off it. A sampled edge (a spline, an ellipse) that is off over a sample left in band stays on the record by its name, undecided, as on main.

**The order in `nearest_on_edge`.** The distance to the nearest point of the whole carrier is read first.
- Past the band: the edge is off.
- Otherwise, the nearest point at an end of the edge or past it: off, and the distance's escalation is dropped.
- An end left open is an answer of its own (`Near::EndOpen`), which refuses and has the box split.

**What makes that drop sound is in `Span::end_gap`.** A box wide enough that its nearest point goes most of a turn is named past the arc's start by a turn, while some members are on the copy before, inside the arc. The gap from the arc's far end held the one copy, so the box said "past the end" over members on the arc. It now holds every copy that the box is named for (`Period::copies_from`), so such a box is left open. On main the `InSpan` verdicts on the record had kept such a box from certifying. The first form of this PR dropped them, which the review found (three members, one on the arc).

The same over-reading stood in one other reader, `extent::span_gap_from_below`, and has the same cure there.

No answer moves at `f64`.

## Measured

- **The reviewer's hunt**, 24,000 drawn loops at seven half widths through both readers, whole records of a box against nine members. For each reader one loop parts with nothing open, at widths 0 and 1e-12: a point on an ellipse 1e6 off the origin, where the sampled walk steps in another order. It has a row of its own. No other does.
- **200,000 wide boxes about an arc**, half widths 0.2, 0.3 and 0.5: 29 closed over a member that stands on the arc before the cure, none now. It costs 59 closed boxes of 2,934.
- **`f64`**: 20,000 drawn loops, the text of every answer hashes as before. The walk's question through the corners first, against the one it asked before: 12,000 drawn loops, none moved.
- **`span_gap_from_below`**: 20 of 200,000 drawn boxes were past a member's own gap, none is now. Only the foot's place in the span is read on both copies; its distance is read at the one point that both are. The other readers that name a parameter so (`on_turn`'s callers, `pair_section`) were drawn or go through the cured door: none wrong of 96,589 decided. `end_root.rs:430` was read and not drawn.
- **PR 9222's drawn cases**, 840 on a coordinate frame and 840 on a tilted one, each at `f64` against a box, measured before the review's fixes. Cases whose records part with nothing open, at box half widths of 0, 1e-12, 1e-10 and 1e-3:

| | main | here |
|---|---|---|
| coordinate frame | 0, 75, 75, 171 | 0, 0, 0, 0 |
| tilted frame | 51, 150, 174, 267 | 0, 0, 0, 0 |

- **`elbow_box box`** of PR 11685's review, 600 rows, also before the fixes: 32 boxes certified on main and 38 here, none lost. One certified box had members that record differently, and none has.
- **The document**: before the review's fixes all seven frames certified in one leaf at a half width of 1e-5, the refused one in 560 s alone, too dear for a row. With them, the refused frame and the upright one were driven again, and certify in one leaf. The other five were not.

## Rows

- `a_box_a_turn_wide_says_no_point_off_that_a_member_has_on`: the review's case through both readers, and an arc a hair short of the whole circle. The box is left open, a smaller one answers, one of no width answers as its member.
- `a_point_at_any_vertex_is_on_the_walked_loop_and_nothing_is_open`: a thin box at each vertex of a loop closes.
- `a_span_gap_over_a_box_is_past_no_members`: three drawn poses of the `extent` reader, red on its old line.
- `a_half_ball_on_a_turned_rod_unites_by_one_record_over_a_thin_box` (slow set, 2.4 s): the union of the document's two bodies, at `f64` and over a box of no width, in five turned frames. On main it parts in four of them.
- `a_loops_walk_reads_a_point_off_it_alike_at_every_member`, `an_edge_off_by_its_ends_reads_as_one_off_by_its_distance`, and `a_point_on_a_tilted_circles_axis_reads_alike_at_both_lanes`: whole records of a box and its members.

Three mutants of the fixes are each red: the gap names one copy, an open end answers off, and an edge that the point is on reads as clear.

## Runs

Hosted, fast set, on this code:
- `geom-core` + `geom-brep` + `topo`, 13,703 tests: no red at the default ε, at 1e-6 and at the least.
- `editor-core` + `sweep` + `step-import`, 7,855 tests: no red at the default and at 1e-6. The least was not run on this code.

Clippy on `geom-core` and `geom-brep`, and the 88 gates, pass.

The slow sets ran before the review's fixes: `geom-brep`, 5,454 tests with 15 reds, and `sweep`, 5,832 with 40, every red one of main's.

## Tracker

Closes `boxfinish/a-ball-on-a-rod-turned-off-the-axes-is-refused-for-where-its-pole-stands-against-the-rim` and `boxfinish/a-box-certifies-a-lifted-ball-whose-members-part-at-a-chart-singularitys-reading`. OVOID's row on a point on a circle's axis stays open for the question of C6 and for `foot_on`.

Opens two, neither made by this change:
- `boxfinish/a-point-on-an-ellipse-far-from-the-origin-is-sampled-in-another-order-by-the-box` (P2), the loop above.
- `boxfinish/a-part-turn-of-a-profile-on-its-axis-certifies-at-no-useful-width` (P2): a cone, a countersink, a drill tip or a lemon through a part turn certifies at a half width of 1e-12 and not at 1e-7, on main too.

Not looked for: why the oblique frames take about six times as long as the upright one.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWWYY8tg9x7H9WHUaMx
