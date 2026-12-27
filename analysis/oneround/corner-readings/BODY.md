## The code

The embedding certificate's walk (`topo::injective`, `topo::clearance`)
now meets a stored line or edge end with a cell's side as the README's
"What an enclosure lets a reader claim" says. Until now three readers
answered from three readings of the same line: the touch took a value
within `few_ulps` of the side as on it, the reach took an end's outward
bound as covered, and the corner cut gave up on a line enclosed wider
than `few_ulps`.

### The one home: `injective::joint`

The reviews found one cause under seven findings: a reader concluded
something from "the cell lies inside this enclosure" and did not ask how wide
the enclosure is. Each was fixed by a check, and the next reader had none. So
the claim itself now carries what was measured. What names a vertex, covers a
side or drops a part of a cell is a type with private fields, built only by a
door that measures an enclosure or states a claim true of every value in it. A
reader that skips the question does not compile. The one width conceded is the
joint's, at a vertex, and what is given up by it lies inside that vertex's box
along both axes: a strip as narrow as a joint and as long as the cell is no
meeting at the vertex.

| type | what it lets a reader say | its doors |
|---|---|---|
| `JointEnd` | the two faces meet, if at all, at one vertex in here | `of`: the enclosure's own box lies in a ball of `2ε` |
| `GivenUp` | this rectangle may go unread, or be named by the vertex | `JointEnd::gives_up`: the rectangle lies in the box on both axes |
| `Stretch`, `EdgeThere` | an edge certainly runs here; some of the edge itself is here, wherever its vertices are read | `within`; `Stretch::holds_the_edge`: the stretch is longer than `8ε` in metres, the `4ε` of its own joint and of a facing edge's, on every line between the cell and the edge's |
| `EmptyCell` | the cell holds none of the face | `of`: takes a `Behind` and an `EdgeThere` |
| `Behind` | none of the face is behind this line, up to it | `of`: every line facing it that may reach the cell, or between it and the line, lies past it whatever the two values are; or the line cuts nothing off |
| `Cover` | this stretch of a line is boundary | `edge`: each end at its near bound, at its far one only where a joint gives up what the side cuts off there; `across_vertex`, true at every value; `past_corner`, the same, and only the way the edge came; `WHOLE` |
| `CornerAt` (`Zero::Point`'s vertex) | this corner of the rectangle stands for the vertex | `of_clips` and the beside case of `of_lines`, true at every value; `of_lines` inside an enclosure, where both lines' box is a `JointEnd`; `built_at`, where the map is built at the vertex, or at an edge's end there |

### Every place that names, covers, empties or runs on, and what it holds

| place | holds |
|---|---|
| a vertex, by the corner of two clips (`zero_of`) | every value: the vertex's quadrant holds the face's part |
| a vertex, by the rectangle's corner (`rect_corners`) | every value beside both lines; a `JointEnd` of both lines' box inside one. The rectangle moves out to both lines' far bounds, so it drops nothing, and only its corner stands for the vertex |
| a vertex, in a plane's or a spline's quadrant or wedge | the map is built at the vertex, or at an edge's end there |
| the shared edge past its certain run (`Reach::Joint`) | a `GivenUp`: the cell's run along the edge, and what the line cuts off it |
| a cell at a vertex (`joint_box`) | the `JointEnd` it returns |
| an edge's cover to its far bound (`line_run`) | a `GivenUp`: that end's range along the edge, and what the clip cuts off across it |
| the cover across a vertex two edges share (`joints`) | every value: the one edge runs up to the vertex, the other on from it |
| a side run on past a corner (`run_on`) | every value: what is past the vertex is past the other line, for an edge that comes to it from that line's face side |
| a side left open (`sides_are_the_faces`) | every value beside the line; inside its enclosure it is not open |
| an empty cell past a line (`vacuous`) | an `EmptyCell`: some of an edge of the line is beside the cell, and a `Behind`. No joint |
| what a clip cuts off a cell (`present_chart`) | a `Behind`, asked of every edge that may reach the cell, read or not |
| a cell off the extent (`sheets`) | every value of the extent's ends |

`joints` and `run_on` also take two readings of one vertex for one place, by
its key. The body's certificates bind those within `4ε`; no enclosure's width
is conceded there.

### What each reader claims, and why it is true of every value held

- **A line is a cell's side** (`on_cell_side`) where its bound nearest the
  cell equals the side: then no value of it lies inside the cell. A cell that
  lies whole inside a line's enclosure has the line on no side for certain, so
  the line is a clip in it. Only `rect_corners` goes on there, with the line
  on the side away from the face, and only at a `JointEnd`. A sphere's line in
  a turned chart is read by the same rule.
- **What lies behind a line** (`Behind`) holds none of the face. Take a point
  of the face there and go straight to the line. The line is met from the side
  without the face, so the face ends before it, at a line on the same axis
  that faces it. So every such line that may reach the cell is asked, whether
  or not it is read in it, and one outside the cell's own list is looked for
  where the line may stand past the cell (`beyond`). An edge on the other axis
  is never crossed, and needs no asking. Neither the line's width nor its
  distance matters, so nothing is conceded and no few ulps are allowed.
- **What an edge reaches** (`reach_into`): *certainly*, from its low end's far
  bound to its high end's near bound; *at a joint*, which carries the
  `JointEnd`s that reach the cell; *perhaps*, where a wider end may lie in
  the cell; or nowhere. *Perhaps* names nothing, and keeps the cell from
  being read as empty, as a joint does whose edge may run through all of it.
- **An empty cell** (`vacuous`) has no edge running through it at any value,
  so it is all face or none, and one certain stretch of one line answers for
  all of it. The line's edges need not cover the cell's side. The stretch is
  longer than `8ε` in metres. Where two edges read their vertex at two places,
  as at the joint that closes a loop round a period, those may lie `4ε` apart,
  and so may the readings at the end of an edge that faces the line. A shorter
  stretch may lie between them, beside a cell full of the face.
- **A shared edge near its end** is named past its certain run only where
  the cell's run along the edge, and whatever its line cuts off the cell, lie
  inside a `JointEnd`'s box, and the edge is itself the whole line or circle.
- **A cell at a vertex** (`joint_box`) also asks that no other vertex's end
  may reach the box, and that the partner's cell is one sheet that its own
  place of the vertex reaches. An end that does not certify may end
  anywhere, so it counts as reaching.
- **A cell off the face's extent** (`sheets`) is empty only where no value
  of the extent's ends puts the face in it.
- **A range a turn on** has one enumerator, `copies_near`. Each copy says
  what it *possibly* holds, rounded outward, and what it *certainly* does,
  rounded inward.
- **Where a whole-turn window starts** (`clearance::turn_start`): past a
  seam's far bound, the farthest of its edges', or inside the gap a face
  leaves round the turn, and in both cases for a whole turn. So no such line
  lies where the window's end overlaps its start. The cover's whole-turn
  window starts in its gap by the same rule (`start_in_gap`). Every clearance question's window goes through it.
- **Where the walk cuts** (`corner_cut`, `line_cut`): at a line's own
  bound, whatever its width. The cut decides which cells are read, never
  what one of them claims. A seam's line, which the face crosses, is not
  cut at.
- **How deep it goes** is each cell's own count of cuts (`Cell::cuts`),
  so a thin cell cut off at a line's bound costs one cut and not the
  depth its width would. Main's counted splits past the budget (PR 10274)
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

### A body the first form of this lost, and what mended it

Once `sheets` conceded nothing, the torus cut off its axis
(`a_torus_cut_off_its_axis_holds_across_its_spiric_caps`) refused at both
scalars, after some 65,500 splits. Its torus faces are under a quarter
turn long and start or end at `u = 0`, but their window was the canonical
turn from `0`, whose end overlaps its start by an ulp. They were read a
second time there, in cells an ulp wide. The few ulps `sheets` used to drop
had hidden that overlap.

The window now starts in the gap. The body holds at both scalars, in about
2 s. The start is `1/√2` of the gap below the face: from the gap's middle a
half-turn face's line falls on a halving, and at `Interval` the body still
refused. The number places the walk's grid and decides nothing.

A face that spans the turn with no seam keeps the canonical turn, and a
line at its end is still read at both ends: *Not yet* in the README, with
its row.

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
| `a_small_cell_in_a_vertexs_enclosure_is_a_joint_up_to_four_epsilon_wide` | the cell's size is asked for the enclosure's; or the size conceded is 1000, 50 or half of it |
| `a_wall_crossed_inside_its_own_lines_enclosure_is_not_certified` | a wide line's box is conceded whatever its width |
| `a_cell_inside_a_wide_extent_end_is_not_read_empty` | a cell inside a wide end of the extent is read as off the face |
| `a_cell_reaching_into_a_wide_end_names_no_edge_there` | an edge covers to its far bound whatever its end's width |
| `a_joint_names_a_shared_edge_alone` | an edge the pair does not share is named at its joint |
| `a_wide_end_reaches_a_cell_by_the_turns_rounding` | a possible range a turn on is rounded inward |
| `a_cell_inside_a_line_at_a_reflex_corner_has_it_away_from_the_face` | the line is put on the face's side |
| `a_corner_enclosed_wider_than_a_joint_is_named_nowhere_in_it` | a rectangle's corner names the vertex whatever the enclosure's width, or nowhere inside one |
| `a_side_inside_a_lines_enclosure_is_not_open` | a side is open inside a line's enclosure |
| `a_cell_off_a_line_is_empty_only_with_nothing_facing_it_between` | a line facing the one a cell is past, or clipped by, is not looked for outside the cell's list |
| `past_an_edges_joint_end_the_other_edge_says_what_is_behind` | past an edge's end inside a joint, a cell is read empty by the edge's line alone, whatever the vertex's other edge does |
| `an_edge_off_the_way_to_a_line_leaves_the_cell_empty` | a facing line counts wherever its edge runs, or a curved edge anywhere does, or none does |
| `a_cell_inside_two_facing_lines_is_presented_whole` | a line that cuts nothing off the cell is asked too |
| `a_facing_line_is_asked_at_every_copy` | only a facing line's copy nearest the cell is asked |
| `a_clip_drops_no_face_beside_an_unread_edge` | an edge left unread at a wide end, or at a joint, is not asked before a clip cuts |
| `a_joint_gives_up_what_lies_in_its_box_on_any_copy` | a joint is asked along one axis alone, or of no copy a turn on |
| `an_edge_runs_on_past_a_corner_only_the_way_it_came` | an edge is run on past a corner whichever way it leaves it |
| `a_cell_beside_an_edges_wide_end_is_not_empty_by_it` | an empty cell is read by an edge's cover, its joint or its run past a corner |
| `a_cell_inside_a_convex_corners_wide_enclosure_is_not_empty_by_its_edge` | the same, by the run past a convex corner |
| `a_cell_beside_a_closing_joints_gap_is_not_empty` | an empty cell is read by a stretch of any length, by one longer than one joint, or by one longer in the chart alone |
| `a_stretch_holds_its_edge_only_where_longer_than_a_joint_in_metres` | the same three, asked of the stretch itself, on a cone, a torus and a cylinder |
| `a_cover_runs_past_an_ends_near_bound_only_with_a_cut_in_its_box` | an edge covers to its near bound alone, or to its far one whatever the clip cuts off |
| `a_joint_gives_up_no_strip_longer_than_itself` | a joint is asked of a cell's height alone |
| `every_point_of_a_face_is_in_what_presents_its_cell`, and `every_point_of_many_faces_…` (slow) | any of the claims above drops a part of a face outside a joint's box, over random faces: some wind the turn, some read a corner at two places up to `4ε` apart |
| `faces_that_cross_along_a_thin_line_are_not_certified` | a side is open inside a line's enclosure |
| `a_window_started_at_a_split_seam_is_off_all_its_edges` | only one of a seam's edges is read |
| `a_whole_turn_window_is_a_turn_from_inside_the_widest_gap` (`cover`) | the cover's window starts at the gap's middle |
| `a_window_started_at_a_wide_seam_holds_a_whole_turn` | the window starts late or at the near bound, or ends short of a turn, or stays |
| `a_whole_turn_starts_in_the_gap_its_face_leaves` | the start stays, or stays for a face that starts inside the strip above 0; moves where it need not; is taken with no gap; or is the face's end or the gap's middle |
| `a_cell_beside_a_convex_corner_its_other_edge_is_stored_into_is_vacuous` | an end's enclosure of any width is read as a joint |
| `an_axis_no_float_splits_gives_way_to_the_other` (`clearance`) | the walk picks an axis no float splits |
| `a_window_takes_exactly_its_dials_halvings`, `an_axis_the_window_does_not_span_counts_whole`, `the_budget_is_read_before_the_grid`, `the_splits_past_the_budget_run_out_as_the_budget` (`clearance`) | the depth budget is read one cut late |
| `the_walk_probes_a_pair_with_a_cell_at_the_budget` (`clearance`) | a cut is not counted |

Some changes show most at bodies. An edge covering only to its near bound
where the end is a joint's loses five bodies' rows at the
default ε: the bar on the meridian plane at `Interval`, the notched half donut
at `f64`, the node of one shared arc, and the wedge through a collar beside the
seam and at other scales. At the least ε (`1.37e-12`) six of the eight rows of
`a_reflex_corner_on_a_cells_side` also red without `line_cut`, and
`the_bar_on_the_meridian_plane_at_f64` with the side of a shared line read the
wrong way round.

### Rows restated in the last pass

| row | asked before | asks now |
|---|---|---|
| `a_cell_past_one_side_of_a_slot_is_read_by_the_other` | a cell apart from the one line it lies past is not decided | it is empty, with nothing facing the line between |
| `a_cell_past_a_reflex_corners_cut_at_the_convex_corner_its_edge_ends_on_is_vacuous` | the edge a tenth short refuses | it is empty: the edge runs beside the rest of the cell |
| `a_cell_past_the_extent_is_read_vacuous_by_its_clipped_rectangle` | the cell unclipped refuses, and clipped it is empty | the clipped half alone: unclipped it is empty too |
| `a_touching_edge_is_not_run_on_past_a_reflex_corner` | the cell refuses | replaced by `an_edge_runs_on_past_a_corner_only_the_way_it_came`, which asks the door |
| `a_joint_names_a_shared_edge_alone` | an edge not shared leaves the cell refused | it is not named, and the cell is presented |
| `edges_of_a_line_that_share_no_vertex_are_not_joined`, `two_lines_on_one_side_stay_two_lines`, `a_spline_charts_edges_are_not_joined` | the edges are not joined, and a cell below them refuses | the first half: the cell is empty by one of the edges |
| `a_vertex_two_edges_of_the_line_begin_at_joins_none` | the cell refuses | the two edges are not joined, asked of `joints` |
| `edges_with_the_face_on_opposite_sides_are_not_joined` | a cell below a slit's line refuses | a cell across it, inside the vertex's wide enclosure, is presented whole |
| `a_line_touches_a_cell_by_every_value_or_a_joints_width` | the widths and gaps a touch allowed | replaced by `a_cell_off_a_line_is_empty_only_with_nothing_facing_it_between` |
| `a_side_inside_a_wide_lines_enclosure_is_not_open` | a side is open inside a line up to `4ε` wide | it is open inside none; renamed `a_side_inside_a_lines_enclosure_is_not_open` |
| `a_straddling_cell_inside_the_joint_names_nothing` | the cell between two lines enclosed about it is presented | the same with its other line exact: with both enclosed, the cell now refuses |

The helper of `a_corner_enclosed_wider_than_a_joint_is_named_nowhere_in_it` is
split in two, so that `faces_that_cross_along_a_thin_line_are_not_certified`
uses the half that sets the plane. What the row asks is as it was.

### What newly holds

Against main at `cc226939dc`, over five poses of each solid:

- **The reflex-corner solids at `Interval`, ε `1.37e-12`**: all 75 solids and
  poses hold; main refuses 23. They are the coaxial seam, on the grid
  and off it, turned, moved out and mirrored, and the bar, the vertex on
  the box face and the notched half donut, mirrored. Main holds all of them at the default ε and at 1e-6, and so
  does this.
- **The node body half, `one_arc_node_bodies(1, π/2)`, at `Interval`**:
  "the rod less the foot" refused across a plane's edge with its own wall,
  as built at every ε and turned at the default one. The line there is
  enclosed `6.8e-15` wide, past the old limit on the corner cut. Its row
  now asks every solid to hold at both scalars. The list of poses that
  refuse, `ACROSS_THE_PLANES_EDGE`, is gone with the function that read it,
  and EMBEDCORNER's finding is closed. EMBED's half-cut rod refused the same
  way and holds too: EMBED measured it on `1f3cb68e80`, and PR 10824 brings
  its row.

The cone top across a box edge refused at the least ε in the pose main then
pinned. All 30 poses now hold there, on main as well: that comes from
PR 10274's splits past the budget. The row asks for `Embedded` at every ε.

The empty cell's touch had a row of its own, for the few ulps it allowed past a
cell's side and for any width of a line. Both are gone, and the row is closed.

### What newly refuses

No body in the suites below that main certifies. A row changes its answer
on purpose: `beside_a_reflex_corner_an_ulp_short_names_no_corner` (it
named the corner moved out by the allowance), and the pinned cell whose
reach and touch flipped together,
`the_reach_and_the_touch_flip_together_on_one_value_at_the_pinned_cell`,
is gone with the two readings it compared.

### What stays

The README's *Not yet* list, each with its row:

- a line at the canonical turn's end on a face that spans the turn with no
  seam;
- the cover's ask (`inward`);
- a turned chart's line whose hull holds the whole cell. What was wider is
  gone: such a line was read as past a cell, or as its side, where any one
  point of its hull was;
- `chart_slack` at the poles and on a spindle, and `misses_by_a_rounding`.

One more finding is filed and not fixed here: a donut with a thin fin on
its crown, which main refuses with the same words.

### What it costs

- A partial torus notched at half its turn, at `Interval` (a reviewer's
  bodies, on the first pass): 430 splits against main's 261, 542 against
  341, 508 against 368. Over all that reviewer's bodies the sum is level,
  113,794 against 112,319. Three such torus bends cut by a block, two
  profiles each, at `f64`: 1,756 against 1,468; 1,693 against 1,678; 1,828
  against 1,522; 1,769 against 1,812; 1,473 against 1,064; 1,410 against
  1,399. Those six refuse on main too, across the same edge
  (`a-torus-corner-of-a-section-row-and-a-spiric-wall-at-a-reflex-angle-is-read-by-no-corner`,
  which now names them).
- A tube of two torus walls whose shared line is about `±2e-5` wide, at the
  symbolic box scalar, takes some fifty times as long as with the line
  exact. Main is the same: 211 splits either way on both, 9 s there and 8 s
  here against under 0.2 s. The time is the scalar's and not this change's,
  so no row is filed from here.

### What ran, and on which head

Main is merged at `de161046d5`, with the exact cone. One file conflicted,
`crates/sweep/tests/self_intersection_proves_injectivity.rs`, in the cone top's
pin of a refusal; the row asks for `Embedded` at every ε, as above.

On `cad823e66d`, the last commit that changes what the code does. After
it, `fbe0be3f28` wraps two lines of comment and README and adds a tracker row,
and the last adds the comment that one gate asks of `NARROWINGS`.

- The unit's rows (`presentation_rows`, the reflex-corner bodies, the cone
  top, the node bodies) at the default ε, 1e-6 and the least ε
  (`1.37e-12`): 727 of 727 at each.
- The body suite, the slow rows of `clearance`, `injective` and
  `self_intersection_proves_injectivity`: 248 of 248 at the default ε. At the
  least ε 236 of 248, and the 12 that fail all failed on main `e75c82f958` too.
- 19 changes planted one at a time against `presentation_rows` and the random
  check over 60,000 faces, 18 of them red. The other does not
  ask a joint for what the shared edge's line cuts off the cell unless the line
  lies wholly inside it, and changes nothing that a stored face can show.

On `fbe0be3f28`:

- Fast sets of `geom-core`, `topo`, `sweep` and `editor-core`, default ε:
  16,315 of 16,315.
- Clippy with `-D warnings`: the four crates with all targets and features,
  and `topo` and `geom-core` with `--lib` and default features. `rustdoc` on
  `topo` and `geom-core` with the doc gate's lints. Format, `work.py lint`,
  `check-gate-features.py --members`, and the 87 gates against `de161046d5`:
  86 clean, and the one that asked for that comment clean with it.

On older heads, and not again since:

- The two soundness rows, random rods through a tube and every poked crown:
  at the default ε on `bcc8ae5d8b`, before `Behind`, and at the least ε on
  `e3fd64ad0a`, before the claims took their types. All pass. The rods take an
  hour and forty minutes at the least ε; main's nightly stops them at its thirty
  at 1e-12.
- On `e3fd64ad0a`, the rods tangent to a cone's side, default ε: 10 of 11.
  `a_rod_crossing_near_the_cones_base_rim_refuses_in_every_order` fails, and
  fails on main with the same words and the same margin
  (`work/green/main-red-the-rod-by-a-cones-base-rim-refuses-at-a-minted-edges-start.md`).
  At the least ε all 11 pass, with
  `a_rod_turned_in_the_tangent_plane_builds_in_every_order` run apart.
- The other changes behind the table above, each made alone on `af61d020a6`
  against the fast `topo` lib rows: 56 changes, 55 of them red, five by rows
  added since. The last is the edge covering only to its near bound, which a row
  now shows as well.

The random check draws faces that wind the turn and corners that two edges read
up to `4ε` apart. Its gate row asks for more than 20 cells read empty where it
asked for 40, because of those draws: at 1e-6 it counted 33 before the stretch
was asked to be longer than two joints. That length takes 112 of some 31,300
cells read empty over 60,000 faces at 1e-9, 127 of some 29,100 at 1e-6 and 71 of
some 27,400 at the least ε. None held any of the face, and nine in ten have a side
of `8ε` or less. They are cut again instead.

A bend notched at half its turn is refused in every pose at `Interval` and the
least ε, here and on main, and has a row on EMBED.

The commits of this branch carry the harness's co-author trailer.
