---
id: a-corner-is-divided-by-a-direction-that-the-kernel-draws
kind: issue
title: A corner of half a turn or more is cut by a direction that the kernel draws, and the cut decides whether a pose refuses
status: open
opened: 2026-12-27
priority: P0
cost: H
---

For the Boolean `topo::star` cuts every corner of half a turn or more, so that each piece is
convex: at its bisector on the walk (`star/walk.rs`), and again by `place()`
(`star/place.rs`) in the widest gap that its neighbours leave. The cut is no
edge of either solid. The readings that it is asked for stand on the record,
and a pose refuses, or a box parts from its members, by where it was put.

Three rules for the place were tried (PR 11794). Each parts some box from its
members with nothing open: where the gaps tie, a rule that chooses by value
turns over, and nobody asks the tie again. "Always cut anew in the widest gap"
parts 34 of the 171 drawn poses that should certify there.

The design is decided: `probe/briefs/design/what-a-point-holds-decision.md` on
`boxfinish/briefs` at 606c565d19e, with the two designers' reports beside it.

**What to do** (its step 3): no corner is cut. Two real edges and, where they
lie on one side of the partner's plane, whether the corner is over half a turn,
say how often the plane crosses it. The split first, then the pierce, then
vertex against vertex. `place()` and the walk's bisectors go.

**The split is done**, and `vertex_section` with it: they read the star's own
edges (`Star::undivided`), and what a corner passes between two of them
(`corner_pass`). So there are two readings of a corner in the tree until
the pierce and vertex against vertex follow. `corner_pass` is the design
and `Star::walk`, `Star::refine` and `star::place()` are not.

It holds the cause of the P0 row
[a corner's divider along the partner's edge](../splice/a-corners-divider-along-the-partners-edge-in-band-refuses-the-corner.md),
whose ball at the least ε is to be run on it.

## What the pierce reads of its corners

A corner of one solid at a point inside a face of the other
(`vtxfac::read_vertex_on_face`), on c5f59104765 at ε = 1e-9. The tables are
`probe/pierce/` on `pointlink/probe-the-pierce`. Each divided corner was read again
beside the build, by `Star::undivided` and `corner_pass::sides_passed` off the sides
that the build gives its two edges.

**By run.** The default sets of `topo`'s unit rows, `sweep`'s and `editor-core`'s `all`, and
351 of `sweep`'s slow rows, those of cones and poles among them, read 57 928 pierces
and 100 907 divided corners.

- *The sides come out the same in every one of them* that is not in the three groups below,
  after the lumps and the folds.
- A divider is off the plane in 56 879, in it at first order in 42 950, and in it by the
  glue's record in 2 800. Of the 42 950 it reads a side one order down in 5 621.
- *Where it reads one order down, nothing hangs on it.* Of the corners across the plane,
  5 335 are straight with their edges on two sides: the plane crosses them once, and the
  side says which half the crossing is put in. The other 40 are whole turns with both
  edges on one side, and pass the other, as the undivided corner does.
- A corner in the plane, with its divider, lumps in pieces that read alike, and alike with
  the whole corner.
- No run ends on a divider of a corner that is tangent to the face.

**The rows that went red with the order turned down** are 74, 17 of them on two of the
lists. Two are gone. Fourteen read no pierce: six are unit rows of `bound_side` and
`sectors`, which read a bisector by hand. Five read one and divide nothing; in two no
divider lies in the plane. In 22 a divider lies in it and reads no side, and in 29 it
reads one. The undivided corner gives the built answer in all but these two, which refuse today and
have to go on refusing:

| Group | Row | Undivided |
|---|---|---|
| a wall all but along the face: one edge in the plane, one off it by its bend | `bisector_nodes::a_pierce_with_no_recorded_branch_lies_flat_in_the_tangent_plane` | its `sweep` is a decided zero |
| a flat corner that is not glued | `germ_plane_torus_frame::a_touching_plane_keeps_its_on_carrier_refusal` | in the plane, and refuses as it does |

**Three groups where the sides of the edges are not enough**:

1. *A plane that grazes a cone along a ruling inside a corner at the apex*
   (`a_plane_grazing_a_tipped_cone_along_a_ruling_refuses_typed`, 32 corners). Both edges
   are on one side and the ruling is in the plane. The split's reading leaves out a ruling
   in the plane, and the pierce would take the vertex for a touch at a point. It is a touch
   along a line, which nobody declared. The refusal is right, and has to stand on the
   ruling's own zero once `bisector_zero_refusal` is not there.
2. *A wall all but along the face*, the row above. The two planes are one to the band at
   the corner's own reach, so there is no line to cross along. The refusal is right: a zero
   `sweep` is a corner in the plane, unglued.
3. *A corner that the glue holds in the face, its tilt in the band at its reach*
   (`glued_pair_rows`, three rows). Asked how it stands to the plane, it has no answer. The
   glue has answered: such a corner is in the face, and its stand is not asked.

The split asks `sweep` at every edge of a curved wall that the plane holds. Here that is
decided and not zero at 1 456 of 1 460 such edges; the other four are group 2's.

**A cusp**, a corner whose two edges leave along one ray and bend apart. By run, its vertex in
a wall (a horn and its complement, seven walls, six operations each: 168 pierces): the walk
refuses each, and so each operation. `Star::undivided` holds the corner and asks nothing.
`sides_passed` asks `turn` in all of them, and `corner_turn` refuses as the walk does, since
it takes no bends. `link::tied` answers all: the horn is `AtStart` and its complement
`FullTurn`. With `turn` under half a turn for the one and a whole turn for the other, the horn passes
nothing and the complement passes the side that its edges are not on, which is right. So
what answers a cusp in the walk has to answer `turn`, and nothing else of the corner.

**By reading.**

- *A direction inside a corner is wanted once*, by `fate::inside`, to say which piece of the
  kept face lies over a dropped corner (`FateCorner`). It is a witness: the pierced face has
  no edge at the point, and the join makes no edge through a corner that is in the face, so
  any direction in it serves. Over half a turn the bounds' sum is none, and the outward
  normal crossed with the next edge is.
- *The germ's ray is the record's.* `germ_line` signs it by the side that the crossing
  comes from, which holds however wide the corner is. `germ_locus` asks which bound is in the
  plane, and of a whole corner that is an edge only for a crossing beside that edge: the
  other ray of a corner over half a turn is inside the face. At an apex
  `pierce_apex_germ` takes the ruling inside a piece; of a whole corner both may be inside,
  and the way the cone crosses the plane tells them apart, as in the split.
- `overlap::corners_meet` reads two real edges and no star: the pierce does not reach it.
- `reduce::germ_in_corner` asks the two edges first and then `SectorShape`'s bisector, a
  drawn direction. It belongs to the sweep's settling inside a face, and to no star.
- At an apex `fan_within_signs` is read by vertex against vertex alone. The pierce reaches
  `middle` only through `fate::inside`, of a corner in the face, which no corner at an
  apex is. `apex_extrema_inside` takes the window it is given, a whole turn too.
- *Three of the readers stay until vertex against vertex is done*, which has them as well:
  `section_span` with `DividerSection` (`BoolSector::of_star`), `clear_dividers`
  (`fate::inside` from `recl`) and `bisector_zero_refusal` (`recl::resolve_bisector_graze`).
  `Around::plane`, and the pierce's entries with no edge that hold a direction, go with it.

**Not established**: how whole records compare over a box, the other two tolerances, the
rest of the slow rows, and `topo`'s `tests/`. The runs compare sides and not germs.

## Who needs a corner under half a turn

Read off the code (the lane of PR 11794, 2026-12-27). Not every caller was
traced.

- **The two ends' sides stand for the inside** (`sector_shape`, "Why convex
  subdivision"): `star::cuts` for the pierce, the pair search's codes. The
  split and `vertex_section::entered_faces` read whole corners. Of an undivided
  corner over half a turn whose two ends read alike, both crossings are missed.
- **`sectors::within` and `within_signs`** (`WithinSectorRead::Within`), read
  by `rays_within`, `insert::germ_dir` and `record_germ_dir`: "left of the
  start and right of the end" is an intersection of two half planes. Over half
  a turn it refuses directions that are inside.
- **`bounds_overlap`, `sector_overlap`**: built on `within`, so an overlap may
  be missed.
- **`star::germ_line`**: the cut's sign picks one ray.
- **`BoolSector::middle`, `fate::inside`**: the sum of the bounds points out
  of a corner over half a turn and vanishes at half; `inside` then refuses as a
  broken invariant.
- **At a cone's apex** `middle`, `fan_within_signs` and `apex_extrema_inside`
  take the bounds' azimuth as the window. Not checked further.
- **`Star::refine`** cuts sectors at a datum's extremum too. Those cuts are
  derived from the two solids and not chosen: this step says whether they stay.

## Who still reads a corner's span at a face that touches itself

There a corner spans directions that its face does not hold
(`boolean::pinch`). Read off the code on 2026-12-27, one line each. All of them
are the Boolean's, and the split's undivided corners take none away:

| Reader | At such a face |
|---|---|
| `sectors::sector_overlap`, of a glued pair, and `runs_into` | held to the arcs after (`Pinches::overlap`, `runs_inside`): a record is made and then filtered, and the `&&` in `recl_sectors` asks two readers where one ray stands. An undivided corner is asked its arcs once, in their place |
| `sector_overlap`, of two unglued parallel planes | the corner's span: it can refuse for directions that the face does not hold. No document drawn does |
| `sectors::within`, `rays_within`, in `insert`'s germs | right: asked of a record that the arcs have kept |
| `fate::place` | wrong: two corners of the dropped face hold one direction, and it ends in an invariant's error (below) |
| `fate::beside`, along an edge of a division | right: a straight corner at one edge |
| `vtxfac::cone_classes` | right in an operand that a boolean made, whose corners are each one face's; else the whole corner ([row](an-edge-beside-a-face-that-no-boolean-divided-is-classed-by-whole-corners.md)) |
| `vtxfac`'s `FateEdge`s, where a vertex pierces a face | right: the edges are the corner's own, over a face that holds every direction at the point |
| `FateCuts::is_substituted` | asks no direction: a set of whole faces |
| `overlap::corners_meet` | the corner's span, of a body at rest whose edge passes a corner of its own face: it can find two corners to meet that do not. Not traced |
| `reduce::germ_in_corner` | one corner's span: the same. Not traced |
| `slit`'s reading of a face's passes, `star::corner::corner_holds` | right of the corners at one vertex, which lie clear of each other |
| the `within` of `edge_join`, `nary` and `solid_pairs` | another function: no corner |

**`fate::place` ends in an invariant's error, on main too**: "a fate cut's end
lies in several corners of the dropped face". Least: `a` as in
[the closed row](../boxfinish/a-boolean-at-a-point-where-a-face-touches-itself-refuses-most-operations.md),
`b` the prism x 0.5–1 over (y, z) = (1.25, 0.75), (0.75, 0.5), (1.5, 0.5),
`b ∩ a`.

**What `boolean::pinch` leaves here**:

- An overlap of two arcs in two parts is read as the first. It takes a sector
  over half a turn, which no divided corner is.
- A corner is held to its arcs at first order. Where the two sectors share only
  a tied ray, or a kept edge leaves along the corner's own edge, the second
  order that the caller read stands. Not read: two sectors that overlap over
  directions the face does not hold and, beside a tied edge of the face, one
  order down as well. The first order then says that they do not overlap. No
  drawn document is one.
- A plane face against a cone's apex is not held to its arcs. Of 24 drawn
  documents, a cone standing with its apex where a flat face touches itself, all
  144 operations refuse (`JoinDesync`, an invariant's error or loose ends).
  None builds, and so none builds wrongly.

## What it is measured on

- The tie poses and hunts of the review of PR 11794
  (`review/a-cut-in-doubt` at 487f09e0502, 171 poses).
- A plate and a post square to its side, through the driver
  (`a_post_square_to_a_plates_side_certifies.rs`, ff083354651 on
  `boxfinish/probe-anew-ec-default`): on main its four boxes certify 1, 1, 0
  (w = 0.4 ± 1e-4) and 1.
- Two wide upright prisms, three pairs over nine widths, as a comparison of
  records; the first is
  [this red row](main-red-an-edge-face-search-over-a-wide-box-reads-an-edge-enter-where-its-nominal-does-not.md).
- A square block with one corner toleranced, under a tilted cut
  (`a-tilted-cut-of-a-square-block-with-a-toleranced-corner-certifies-over-no-range`):
  ten of sixty cuts are refused, and the block's outline and the plane say which.
- Documents that a changed place loses, so that no cure may:
  `a_block_flush_on_one_whose_side_moves_certifies`,
  `a_union_across_a_slanted_wall_certifies_over_a_corner_sliding_along_it`,
  `the_valley_through_the_boolean_fills_in_either_order`,
  `one_declared_radius_decides_equal_radii_at_the_germ_…`.

**Done when** no reader of `star` is handed a direction that is no edge, the
tie poses and the hunts of PR 11794 find no box that parts, whole records
compared, and the P0 row's poses answer.
