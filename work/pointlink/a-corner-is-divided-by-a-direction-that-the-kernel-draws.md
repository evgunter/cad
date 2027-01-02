---
id: a-corner-is-divided-by-a-direction-that-the-kernel-draws
kind: issue
title: A corner of half a turn or more is cut by a direction that the kernel draws, and the cut decides whether a pose refuses
status: open
opened: 2026-12-27
priority: P0
cost: H
---

`topo::star` cuts every corner of half a turn or more, so that each piece is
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

It holds the cause of the P0 row
[a corner's divider along the partner's edge](../splice/a-corners-divider-along-the-partners-edge-in-band-refuses-the-corner.md),
whose ball at the least ε is to be run on it.

## Who needs a corner under half a turn

Read off the code (the lane of PR 11794, 2026-12-27). Not every caller was
traced.

- **The two ends' sides stand for the inside** (`sector_shape`, "Why convex
  subdivision"): `star::cuts` for the split and the pierce,
  `vertex_section::entered_faces`, the pair search's codes. Of an undivided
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
(`boolean::pinch`). Read off the code on 2026-12-27, one line each:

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

## What it decides along a line that a face holds

An edge of a solid can lie inside one of the solid's own faces, and the other
solid's edge on the same line. `recl_edges` reads that face about the line only
where the divider of its half-turn lies on the line (`recl::Folded`). By run,
on 7,200 drawn operations
([their row](a-solid-along-a-line-that-a-face-holds-refuses-at-most-poses.md)):
where the other solid's two sides there are on both sides of the face, a line
off the divider ends in "odd number of surviving crossing records at a vertex
pair" (408 operations, every one off it), and a line on it does not. With no
divider there is no such mention of the face at all, so the vertex-against-vertex
part has to ask it of the corner that holds the line.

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
