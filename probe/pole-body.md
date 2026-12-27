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

It says nothing new of a box astride the arc's start: its members before the start are named a turn on, past the far end, and whoever reads the far end reads the start as well. `nearest_on_edge` does. Both docs say so.

The same over-reading stood in one other reader, `extent::span_gap_from_below`, and has the same cure there.

No answer moves at `f64`.

## Measured

- **The reviewer's hunt**, 24,000 drawn loops at seven half widths through both readers, whole records of a box against nine members. For each reader one loop parts with nothing open, at widths 0 and 1e-12: a point on an ellipse 1e6 off the origin, where the sampled walk steps in another order. It has a row of its own. No other does.
- **200,000 wide boxes about an arc**, half widths 0.2, 0.3 and 0.5: 29 closed over a member that stands on the arc before the cure, none now. It costs 59 closed boxes of 2,934.
- **`f64`**: 20,000 drawn loops, the text of every answer hashes as before. The walk's question through the corners first, against the one it asked before: 12,000 drawn loops, none moved.
- **`span_gap_from_below`**: 20 of 200,000 drawn boxes were past a member's own gap, none is now. Only the foot's place in the span is read on both copies; its distance is read at the one point that both are. `on_turn`'s callers: none wrong of 96,589 decided. `end_root.rs:430` was read and not drawn. One reader is wrong, on main too, and is not cured here: `pair_section`'s `within_span`, where a foot has no reach, asks the far end alone (a row below).
- **PR 9222's drawn cases**, 840 on a coordinate frame and 840 on a tilted one, each at `f64` against a box, measured before the review's fixes. Cases whose records part with nothing open, at box half widths of 0, 1e-12, 1e-10 and 1e-3:

| | main | here |
|---|---|---|
| coordinate frame | 0, 75, 75, 171 | 0, 0, 0, 0 |
| tilted frame | 51, 150, 174, 267 | 0, 0, 0, 0 |

- **`elbow_box box`** of PR 11685's review, 600 rows, also before the fixes: 32 boxes certified on main and 38 here, none lost. One certified box had members that record differently, and none has.
- **The document**: before the review's fixes all seven frames certified in one leaf at a half width of 1e-5, the refused one in 560 s alone, too dear for a row. With them, the refused frame and the upright one were driven again, and certify in one leaf. The other five were not.

## Rows

- `a_box_a_turn_wide_says_no_point_off_that_a_member_has_on`: the review's case through both readers, and an arc a hair short of the whole circle. The box is left open, a smaller one answers, one of no width answers as its member.
- `a_point_at_any_vertex_is_on_the_walked_loop_and_nothing_is_open`: a thin box at each vertex of a loop closes, by the reader and by the walk.
- `a_point_that_is_not_placed_against_a_loop_is_held_on_it`: a point in the band of an edge counts as on the loop.
- `a_span_gap_over_a_box_is_past_no_members`: three drawn poses of the `extent` reader, red on its old line.
- `a_half_ball_on_a_turned_rod_unites_by_one_record_over_a_thin_box` (slow set): the union of the document's two bodies, at `f64` and over a box of no width, in five turned frames. On main it parts in four of them.
- `a_loops_walk_reads_a_point_off_it_alike_at_every_member`, `an_edge_off_by_its_ends_reads_as_one_off_by_its_distance`, and `a_point_on_a_tilted_circles_axis_reads_alike_at_both_lanes`: whole records of a box and its members.

Mutants, each red: the gap names one copy; an open end answers off; an open end drops what it left open; an edge that the point is on reads as clear; the walk asks its edges as before; the walk takes a refusal to place a point for "off".

## Runs

On this head, main b546a8ec11c merged, hosted, fast set at the default ε:
- `geom-core` + `geom-brep` + `topo`, 13,736 tests: no red.
- `editor-core` + `sweep` + `step-import`, 7,870 tests: one red, main's own, `refusal_concision_chains::every_node_refusal_renders_within_the_budget` ("Profile/MeetingUndecided renders 81 words, over 75"; [its row](../blob/main/work/green/main-red-closure-yml-is-red-after-pr-11921-merged.md)).

The hosted runs came one commit before the last, which only lists two rows in the slow set.

Before the last fixes and that merge: the first group at 1e-6 and at the least ε, and the second at 1e-6, no red. The second at the least ε was not run.

Here, on this head:
- The new and edited rows, alone, at 1e-9, 1e-6 and 1.37e-12: all pass. Two take 7.6 s and 10.4 s and are in the slow set, as the turned rod's is (2.6 to 3.5 s); each of the others is 0.1 s or less.
- The slow rows of the readers it changes (`chart_singularity`, `curve_pair`, `end_root`, `extent`, the sphere, cylinder and cone pairs, `m5_pr7_ssi`), at the default ε: 257 run, 8 red, each with its row on main: five of `cone_pair_section`, `two_arc_held_ellipses_through_one_point_meet`, and two of `m5_pr7_ssi`.
- `scripts/doc-gate.sh --workspace-pass`, the 88 gates, and clippy on `geom-core` and `geom-brep` pass.

The whole slow sets ran before the review's fixes: `geom-brep`, 5,454 tests with 15 reds, and `sweep`, 5,832 with 40, every red one of main's.

## Tracker

Closes `boxfinish/a-ball-on-a-rod-turned-off-the-axes-is-refused-for-where-its-pole-stands-against-the-rim` and `boxfinish/a-box-certifies-a-lifted-ball-whose-members-part-at-a-chart-singularitys-reading`. OVOID's row on a point on a circle's axis stays open for the question of C6 and for `foot_on`.

Opens three, none made by this change:
- `boxfinish/a-point-on-an-ellipse-far-from-the-origin-is-sampled-in-another-order-by-the-box` (P2), the loop above.
- `boxfinish/a-part-turn-of-a-profile-on-its-axis-certifies-at-no-useful-width` (P2): a cone, a countersink, a drill tip or a lemon through a part turn certifies at a half width of 1e-12 and not at 1e-7, on main too.
- `boxfinish/a-site-astride-its-arcs-start-is-inside-at-the-stop-alone` (P2): `within_span` above.

Not looked for: why the oblique frames take about six times as long as the upright one.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWWYY8tg9x7H9WHUaMx
