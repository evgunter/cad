---
id: the-reach-reads-a-joints-enclosure-and-the-touch-its-held-value-so-ks-tie-is-open-again
kind: issue
title: The reach reads an edge's end as its joint's enclosure and the touch the other line's held value, so K's tie can read two values again
status: open
opened: 2026-12-09
priority: P3
---


Found by both reviews of PR 8821 (`embedsmooth/lift-corners`; review A
MINOR-5, review B MINOR-3), by inspection. It reopens the configuration
EMBEDCHART's closed item
`work/embedchart/a-clips-edge-end-a-rounding-wide-at-interval-reads-as-reaching-the-cell-past-it.md`
fixed (PR 8328, design K).

## Finding

Two readings in `crates/topo/src/injective.rs` meet at a cell beside a
corner:

- **the reach** (`meets`, ~3214) reads an edge's range along its line
  from `Use::image`, which since PR 8821 is the joint's one enclosure
  (`clearance::image_ends`): the hull of the meet and both images' own
  values there;
- **the touch** (`within_touch`, ~4358, through `on_cell_side`) reads the
  other line's held value, `Iso::at`, alone.

K made the two read one value: it read an image's end at a corner as the
meet (`corner_or_map`), the value the touch reads, so the reach was the
touch at the tie. Under the enclosure, where an image's map runs past
the meet by even an ulp, the reach reads the edge's end out to the map's
end while the touch reads the line at the meet. At a cell whose side
sits at that line's far bound plus `few_ulps`, the touch reads the line
outside the cell and the reach reads the edge reaching into it: the
disagreement K fixed.

K's traced cell is the turned collar's bore wall at `Interval`, `u` from
`0` to `3.07e-3` beside the seam. There the floor's end at the seam is
now the hull of the seam's held `u`
`[6.283185307179585, 6.283185307179588]` and the floor's map
`[6.283185307179583, 6.283185307179592]`, the map's width, as before K.
`injective::corner_reach_rows::the_reach_and_the_touch_flip_together_on_one_value_at_the_pinned_cell`
pins `meets` and `within_touch` on a stated range ending at the line's
own value, a range no production reader now hands the reach.

No current row reaches such a cell: the wedge's turned pose has held by
its window since PR 8309, and
`a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose` passes on
PR 8821 at 1e-9 and 1e-6. So this is a configuration open again, not a
red.

## What a fix needs

The touch and the reach reading one value at a joint: the touch reading
the same joint enclosure the uses hold (the line's held value hulled
with the images' ends at its corners), or the reach reading the meet
where the touch does, which is K's reading and contradicts the README's
one-reading row. A row on a body that reaches the tie, if one can be
built; otherwise a unit row on a stated chain whose image runs an ulp
past the meet, through `present_chart` rather than `meets` alone.

## 2026-12-12: the slack under this tie carries a valid class (ONEROUND U13, PR 9030)

U13 measured what holds this tie apart today. With the reach and cover's
`inward` and the touch's `few_ulps` all read exactly, four bodies that
main embeds at `f64` refused on `Departure`: the bar on the donut's
meridian plane (`T ∪ P`, `Uncertified { 4v1, 10v1, Edge(17v1) }`), the
notched half donut, the vertex on the box face, and the coaxial seam
mirrored (`crates/sweep/tests/a_reflex_corner_on_a_cells_side.rs`). On
the bar both slacks had to come back; either alone stays red. The reach
read an edge into a cell 182 times there, and the touch read a cell past
a line 835 times. U13 left both slacks charged and filed the design read
as `work/oneround/the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps.md`
(ONEROUND, P1, design): which reading of a corner's end, the joint's hull
or the meet alone, the reach, the cover and the touch share.

