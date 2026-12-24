## The code

The embedding certificate's walk (`topo::injective`, `topo::clearance`)
now meets a stored line or edge end with a cell's side as the README's
"What an enclosure lets a reader claim" says. Until now three readers
answered from three readings of the same line: the touch took a value
within `few_ulps` of the side as on it, the reach took an end's outward
bound as covered, and the corner cut gave up on a line enclosed wider
than `few_ulps`.

### What each reader claims, and why it is true of every value held

- **A line is a cell's side** (`on_cell_side`) where its bound nearest the
  cell equals the side: then no value of it lies inside the cell. Or
  where the cell lies whole inside the line's enclosure: then the line is
  the cell's side away from the face. The face may lie anywhere in that
  cell, and the reading claims that no part of it is filled for certain.
- **What an edge certainly covers** (`line_cores`, `meets_core`) runs
  from its low end's far bound to its high end's near bound. Every value
  of both ends leaves that part covered. An end enclosed wider than a
  joint concedes is not read as a joint (`a_wide_end_reaches`): the face
  is in every cell that end may lie in.
- **A shared edge near its end** is named past its certain run only where
  the cell lies inside the end vertex's joint enclosure, to one side of
  the edge's line, and the edge is itself the whole line or circle. What
  is read along it is then true past any end, and a meeting there is one
  the joint already concedes.
- **A cell at a vertex** (`joint_box`) is conceded where it lies inside
  both lines' enclosures at a vertex both faces hold by key, is no wider
  than a joint concedes, no other vertex's end may reach it, and the
  partner's cell is one sheet that its own place of the vertex reaches.
  An end that does not certify may end anywhere, so it counts as reaching.
- **Where the walk cuts** (`corner_cut`, `line_cut`): at a line's own
  bound, whatever its width. The cut decides which cells are read, never
  what one of them claims. A seam's line, which the face crosses, is not
  cut at.
- **How deep it goes** is each cell's own count of cuts (`Cell::cuts`),
  so a thin cell cut off at a line's bound costs one cut and not the
  depth its width would. Main's counted splits past the floor (PR 10274)
  are kept and read this count. The refusal says "a cell cut 40 times".

`reaching_ranges`, from SECTCONE's PR 9577, read an edge that leaves a
corner from the touching line's bound. The certain reach replaces it: it
answers the same cells without naming a second line. Its three rows stay.
`a_cell_beside_a_convex_corner_its_other_edge_is_stored_into_is_vacuous`
gains the end enclosed a tenth wide, and asks a line stored into the cell
to be read as running in. `an_edge_stopped_at_a_corner_reaches_a_cell_a_turn_round`
is now `an_edge_short_of_a_cell_at_its_near_end_reaches_it_a_turn_round`,
since nothing is stopped at a corner. The third,
`an_edge_leaving_a_reflex_corner_into_a_cell_keeps_its_range`, asks what
it asked.

### Rows, and the change that reds each

In `injective::presentation_rows`, unless marked `clearance`.

| row | red when |
|---|---|
| `a_straddling_cell_inside_the_joint_names_nothing` | a cell inside a line's enclosure does not have it as its side; or a cell the edge's line crosses names the edge |
| `a_spline_side_a_joint_wide_names_nothing` | an edge that is not its own whole line or circle is named past its end |
| `a_cell_past_the_joint_names_nothing` | the cell need not lie inside the end's enclosure |
| `a_seam_is_not_cut_at_its_near_bound` | a seam's line cuts too |
| `the_departure_certifies_a_corners_box_at_its_vertex_alone` | the departure does not ask `joint_box` |
| `a_box_whose_partner_lacks_the_vertex_is_no_joint` | the partner is not asked for the vertex |
| `a_box_beside_a_part_of_the_partner_away_from_the_vertex_is_no_joint` | the partner is asked for the vertex by key alone |
| `a_box_beside_a_partner_cell_that_is_not_one_sheet_is_no_joint` | the partner's cell may be more than one sheet |
| `a_box_of_two_edges_ends_is_no_joint` | the two lines may belong to edges with no shared corner |
| `a_box_two_joints_reach_is_no_joint` | another vertex's end is not looked for |
| `a_box_an_uncertified_end_may_reach_is_no_joint` | an end that does not certify is read as not reaching |
| `a_box_past_the_lines_enclosures_is_no_joint` | the cell need not lie inside the two enclosures (six fold and crossing rows red too) |
| `a_box_wider_than_the_joint_concedes_is_no_joint` | the box's size is not asked |
| `a_cell_beside_a_convex_corner_its_other_edge_is_stored_into_is_vacuous` | an end's enclosure of any width is read as a joint |
| `an_axis_no_float_splits_gives_way_to_the_other` (`clearance`) | the walk picks an axis no float splits |
| `a_window_takes_exactly_its_dials_halvings`, `an_axis_the_window_does_not_span_counts_whole`, `the_floor_is_read_before_the_grid`, `the_splits_past_the_floor_run_out_as_the_floor` (`clearance`) | the floor is read one cut late |
| `the_walk_probes_a_pair_with_a_cell_at_the_floor` (`clearance`) | a cut is not counted |

Two changes red no unit row, only the bodies of
`a_reflex_corner_on_a_cells_side`, and only at ε 1e-12: without
`line_cut` six of its eight rows red, and with the side of a shared line
read the wrong way round `the_bar_on_the_meridian_plane_at_f64` does.

### What newly holds

Against main at `cc226939dc`, over five poses of each solid:

- **The reflex-corner solids at `Interval`, ε 1e-12**: all 75 solids and
  poses hold; main refuses 23. They are the coaxial seam, on the grid
  and off it, turned, moved out and mirrored, and the bar, the vertex on
  the box face and the notched half donut, mirrored. Main holds all of them at the default ε and at 1e-6,
  and so does this.
- **The node body half, `one_arc_node_bodies(1, π/2)`, at `Interval`**:
  "the rod less the foot" refused across a plane's edge with its own wall
  at every ε. The line there is enclosed `6.8e-15` wide, past the old
  limit on the corner cut. Its row now asks every solid to hold at both
  scalars, and EMBEDCORNER's finding is closed.

The cone top across a box edge refused at 1e-12 in the pose main then
pinned. All 30 poses now hold there, on main as well: that comes from
PR 10274's splits past the floor. The row asks for `Embedded` at every ε.

### What newly refuses

No body in the suites below that main certifies. A row changes its answer
on purpose: `beside_a_reflex_corner_an_ulp_short_names_no_corner` (it
named the corner moved out by the allowance), and the pinned cell whose
reach and touch flipped together,
`the_reach_and_the_touch_flip_together_on_one_value_at_the_pinned_cell`,
is gone with the two readings it compared.

### What stays

The README's *Not yet* list: the empty cell's touch (`vacuous`), the
cover's ask (`inward`), the re-posed sphere line, `chart_slack` at the
poles and on a spindle, and `misses_by_a_rounding`. Each has its row. Two
more findings are filed and not fixed here: a line in a full-turn
window's strip read at both ends, and a donut with a thin fin on its
crown, which main refuses with the same words.

### What ran, and on which head

On `b3e0000e16`, main merged at `cc226939dc`; the head after it adds this
file alone.

- Fast sets of `geom-core`, `topo` and `sweep`, default ε: 10,679 of
  10,679.
- The unit's rows (`presentation_rows`, `floor_rows`, the reflex-corner
  bodies, the cone top, the node bodies) at the default ε, 1e-6 and
  1e-12: 660 of 660 at each. The 75 solids and poses as well, at each.
- The 20 changes behind the table above, each made alone: every one red,
  876 of 876 lib rows green without them.
- Clippy with `-D warnings`: the four crates with all targets and
  features, and each `--lib` with default features. `rustdoc` on `topo`,
  `geom-core` and `sweep` with the doc gate's lints. Format, `work.py
  lint`, and the 84 gates with `GATE_BASE` at that main.

Not run on this head: the slow sets, the least ε, and the two soundness
rows (crowns and random rods). Both soundness rows passed at 1e-12 on
`2b4d4fd8ee`, before this merge. All of these run once PR 9580 is merged
in, which raises the least ε.
