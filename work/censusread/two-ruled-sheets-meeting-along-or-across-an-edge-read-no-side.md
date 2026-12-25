---
id: two-ruled-sheets-meeting-along-or-across-an-edge-read-no-side
kind: issue
title: Arm 2 reads no side where a cylinder or cone meets another solid's edge along its own ruling, or crosses it there
status: open
opened: 2026-12-25
priority: P2
cost: H
---

Left by `touch-sites-read-no-side-for-an-edge-on-a-ruled-face`, which
reads the third arm, an edge lying in a planar face.

## What

`census::TouchSite` reads a touch of two solids at a line edge. Where a
face of either edge is a cylinder or cone that the edge is a ruling of,
two arms refuse `TouchUnread::Curved(Unreadable)`:

- **`EdgeEdge`**, two coincident line edges: a rod's seam on a block's
  corner edge, or two rods' seams on one line;
- **`EdgeCross`**, two edges crossing at a point: a rod's seam over a
  block's edge, which every rod longer than its block has twice.

So does a rod's seam that ends in the other solid's face
(`VertexOnFace`): its links hold the cap's circle.

The backstop scans a seam in a face ahead of the edges' touches, so a rod
that runs out past the block on both sides, its seam in the block's top, is
decided by the seam. What stays undecided is a pair that meets at these
alone, any pair at rest, and a rod whose seam ends inside the top
(`an-unread-seam-end-hides-the-overlap-its-seam-decides`).

## What is missing

**`EdgeEdge`.** `census::line_wedges` reads each sheet by its direction at
the edge's middle, levered at the edge's length. For a ruled sheet that is
its tangent, which says nothing of where the arc bends back. The chord
(`link::FaceSector::chord`) answers that against one *plane* that the
edge lies in. Here the other side is an edge's two sheets, so it needs:

- the chord's side read against both sheets of the other edge, each a
  half-plane and not a whole plane, so that a sheet of the other edge
  between the arc and its chord refuses (`link::chords_clear` asks that of
  the edge's own sheets only);
- where both edges have a ruled sheet, the two lenses held apart, and a
  pair of sheets tangent along the line read by the difference of their
  bends, which no chord reads;
- for each verdict its own lever, as the edge-in-face reading has
  (`link::ChordReach`): a crossing only within what the other solid's
  sheets cover.

**`EdgeCross`** and the seam's end are readings at a point, and no edge
lies in the other's plane, so the chord's argument does not start. The
tangent cone does read such a point inside one solid
(`rest::one_material`). Between two solids `rest::judge` takes only links
of real points. It needs the same question asked of two tangent cones, and
the order after it where they tie.

## Evidence

`crates/sweep/tests/a_ruled_edge_in_another_solids_face.rs`: with the rod
at rest on the block (its seam in the top, tangent), the seam's touch
reads a rest and the pair is still `CensusUndecidable`, by these touches
and by the backstop's own refusal of a curved face in reach
(`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).
