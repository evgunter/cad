**A half ball on a rod, turned off the coordinate axes, was refused at every width.** It now certifies in one leaf.

## What was wrong

Tier 3 places each pole of the ball against the edges of a face. The pole stands on the axis of the ball's rim. In a turned frame doubles put it a rounding off that axis: 6.1e-17 m here, printed. So `f64` named the nearest point of the rim by the angle of that rounding and read it against the edge's two ends. The box holds the axis, where every point of the rim is as near, and read one distance. Both answered that the pole is off the edge, with different records and nothing open, so the leaf was refused and never split.

## What changes

Whether a point is on an edge is asked as one candidate of a search (`chart_singularity::asked`, over `k_stats::read_candidate`). An edge that the point is off leaves nothing on the record, whichever reading said so. Both readers go through it:
- `place_on_boundary`, which places a pole or an apex against a face's edges;
- `walk_loop`, which asks which singular points a loop runs through. There the vertex that the edge leaves is read inside the same candidate, and the first edge that is not off the point ends the search, as before.

The samples of a spline (`sampled_near`) and the one distance of a point on a circle's axis (`Nearest::Every`) are read inside it too. Nothing else in the file asks a point against an edge.

In `nearest_on_edge` the distance to the nearest point of the whole carrier is read first.
- Past the band: the edge is off.
- Otherwise, the nearest point at an end of the edge or past it: off, as before, and the distance's escalation is dropped. The ends decide it at every member of a box, whatever the distance reads there.
- An end left open keeps its escalation, so the box is split.

No answer moves at `f64`. The ends are read as an exact order, so at a point an end reads one side or a tie, and the vertices are asked before any edge.

## Measured

The drawn cases and `elbow_box` were measured on the head before `walk_loop` went through the search, the document on this code.

- **PR 9222's drawn cases**, 840 on a coordinate frame and 840 on a tilted one, each at `f64` against a box. Cases whose records part with nothing open, at box half widths of 0, 1e-12, 1e-10 and 1e-3:

| | main | here |
|---|---|---|
| coordinate frame | 0, 75, 75, 171 | 0, 0, 0, 0 |
| tilted frame | 51, 150, 174, 267 | 0, 0, 0, 0 |

  No answer parts, on main or here.
- **`elbow_box box`** of PR 11685's review, 600 rows: 32 boxes certified on main and 38 do here, none lost. One certified box had members that record differently, and none has. 3 parted with nothing open, and none does.
- **The document**: the refused frame certifies in one leaf at a half width of 1e-5. It takes 560 s alone, too dear for a row. The upright one certified before `walk_loop` went through the search and was not driven again after. The other five frames were driven before the cure, on PR 11794's head.

## Rows

- `a_half_ball_on_a_turned_rod_unites_by_one_record_over_a_thin_box` (slow set, 2.4 s): the union of the document's two bodies, at `f64` and over a box of no width, in five turned frames. On main it parts in four of them, the document's own included, at the document's readings.
- `a_loops_walk_reads_a_point_off_it_alike_at_every_member`: whole records through `walk_loop`, a box and five members of a point beside an edge's circle, and a pole on an axis. On main it is red because an end stays open over the box, which splits a leaf and does not part it.
- `an_edge_off_by_its_ends_reads_as_one_off_by_its_distance`: the whole record of a box and of five members, a point in band of the arc's end, and one beside its middle, which stays open.
- `a_point_on_a_tilted_circles_axis_reads_alike_at_both_lanes` held the answer alone and now holds the record.

Each of three mutants turns one of the last two red (tried before `walk_loop` went through the search): an edge that is off keeps its record, the distance's escalation is kept, the ends are asked where the distance is clear.

## Runs

Hosted, fast set, on this code (the commits after it touch a lint attribute and the test config alone):
- `geom-brep` + `topo`, 11,739 tests: no red at the default ε and at the least; one at 1e-6, main's `a_site_off_the_carrier_is_at_the_seat_its_foot_is`.
- `editor-core`, 3,890 tests, at the default: no red.
- `sweep` + `step-import`, 3,918 tests, at the default: no red.

`editor-core`, `sweep` and `step-import` ran at 1e-6 and the least on the head before `walk_loop` went through the search: no red but main's `a_spheroids_body_is_crossed_and_compared_by_no_door_yet` at 1e-6. The slow set was not run, apart from the new row (at the three ε).

Clippy on `geom-brep` and `sweep` and the 88 gates pass.

## Tracker

Closes `boxfinish/a-ball-on-a-rod-turned-off-the-axes-is-refused-for-where-its-pole-stands-against-the-rim` and `boxfinish/a-box-certifies-a-lifted-ball-whose-members-part-at-a-chart-singularitys-reading`. OVOID's row on a point on a circle's axis stays open for the question of C6 and for `foot_on`.

Not looked for: why the oblique frames take about six times as long as the upright one.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWWYY8tg9x7H9WHUaMx
