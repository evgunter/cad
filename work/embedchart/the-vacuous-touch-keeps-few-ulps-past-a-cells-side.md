---
id: the-vacuous-touch-keeps-few-ulps-past-a-cells-side
kind: issue
title: vacuous reads a cell as empty beside a line it may not be wholly past, up to a joint's width and a few roundings
status: open
opened: 2026-12-19
priority: P1
cost: M
---


## Finding

Found by ONEROUND's corner-readings unit. The rule it lands under
(`crates/geom-core/README.md`, "What an enclosure lets a reader claim") reads a
cell as holding none of the face where every value of a line is at or past the
cell's far side. `vacuous` (`crates/topo/src/injective.rs`) makes two exceptions
to it:

1. **A joint's width.** One value of the line is enough where the line is at
   most `4ε` across in metres along the cell (`injective::joint::ThinLine`).
   Until 2026-12-26 one value of a stored line was enough at any width.
2. **A few roundings.** The cell's side is taken `few_ulps` out.

What it costs: a strip of the face up to that wide goes unread wherever a line
runs, and not only at a vertex that both faces hold. A crossing in it would
not be seen. No body with one is known.

## The bodies that need them

Each taken out alone, on ONEROUND's `bcc8ae5d8b`.

**The width.** Lost at the default ε, `Uncertified`, `Departure`, 40 cuts deep:

- in `a_reflex_corner_on_a_cells_side`: `the_bar_on_the_meridian_plane_at_interval`,
  `the_coaxial_seam_at_interval`,
  `the_coaxial_seam_off_the_grid_is_cut_at_its_reflex_vertex`,
  `the_notched_half_donut_is_embedded_at_f64` (its bodies at `Interval`);
- in `self_intersection_proves_injectivity`:
  `a_node_of_one_shared_arc_is_parted_by_its_pencil`,
  `a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose`.

The first five are lost at 1e-6 and at the least ε, `1.37e-12`, too, and there
`the_vertex_on_the_box_face_at_interval` with them. The sixth is
lost at the least ε as well, and was not asked at 1e-6.

**The roundings.** One body, at the least ε:
`the_notched_half_donut_is_embedded_at_f64`, mirrored across a generic plane. It
runs out of pairs (65,536) between faces `4v1` and `9v5`; with them it holds in
under 5 s. At `f64` a line and a cell's cut are points, so two readings of one
value can stand a rounding apart, with no enclosure to hold the difference. At
the default ε the fast sets and the 245 slow rows pass without them.

## What closes it

A cell inside a line's enclosure, or a rounding off it, read by a claim true of
every value, with the bodies above still embedded. Such a cell may hold a strip
of the face, so some reading has to answer for the strip. The cell on the line's
face side cannot: it stops at the line's near bound, and the strip is past it.
Either that cell is taken on to the line's far bound, so that one presentation
holds the strip with the face beside it, or the pair of the thin cell is
certified from the shared edge that bounds it. Neither was tried. The roundings go where the cell
is cut at the line's own value, or the line is placed once and read there by
every reader.
