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
own value, a range no production reader now hands the reach. (That row,
`meets` and `within_touch` are gone since ONEROUND's corner readings,
2026-12-24: the reach meets an end by its enclosure's near bound, and a line
is a cell's side by its own near bound, neither with a slack.)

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

## 2026-12-14: a current row reaches the tie (EMBEDCHART, lane `embedchart/plane-curve-past-reflex`)

"No current row reaches such a cell" no longer holds. The notched half
donut's `T − P` at `Interval`, in the four poses but mirrored (as built,
turned about a generic axis, a hundred units out, on non-dyadic
coordinates), pinned at the default ε, 1e-6 and 1e-12 and traced at
the default ε, is
`crates/sweep/tests/a_reflex_corner_on_a_cells_side.rs`'s
`the_notched_half_donut_is_embedded_at_f64`, pinned refusing
`Uncertified { Departure }`: torus `4v1` against plane `7v5` across
`18v1`, at depth 40. Main `adb627477f`, probes on
`embedchart/plane-curve-past-reflex-measure` (`TMP_CC`, `TMP_SITE`).

The floor cell is the torus's `u ∈ (1.5707948287667843,
1.5707963267948974)`, `v ∈ (1.5707903346824896, 1.5707963267949423)`,
at the convex vertex `10v1` `(π/2, π/2)`, where the shared meridian
`18v1` (`u = π/2`, face side `u > π/2`) meets the parallel `9v1`
(`v = π/2`, `u ∈ [π/2, π]`, face below):
- **the touch** reads the meridian's held value
  `[1.5707963267948957, 1.5707963267948974]`, so the cell, on its
  non-face side, is `outside` it;
- **the reach** reads `9v1`'s range along its line from its image, the
  joint's enclosure, whose end at `10v1` is enclosed down to
  `1.570796326794894` (as `run_on` reads it; `meets`' own range was not
  printed, but the clip is taken, so `meets` read the edge as reaching).
  The cell's `u` side taken in by `few_ulps` is `1.5707963267948946`, so
  the range crosses it by `6e-16`: the parallel clips `YHi`, and its edge
  does not cover the rectangle's `u` span. `Local(None)` at
  `sides_are_the_faces`, at every depth.

Read at one value (the meridian's held value, which the touch reads),
the parallel's end lies at the cell's side and does not reach it. The
cell is then asked of `vacuous`, which also needs the meridian
continued past `10v1` to cover it; that has not been measured. The
plane partner is presented (its curve read past `10v1`, run on in the
turned and non-dyadic poses), and the torus carrier reads it zero and
departing, but its arm reads no past curve.

## 2026-12-18 — one case read at one value (SECTCONE, PR 9577)

SECTCONE's `sectcone/mirrored-bar` lane met this tie on the mirrored
bar (a torus band beside the meridian's convex vertex on its top
parallel) and fixed it in `present_chart_in` for one case:
`reaching_ranges` reads an edge that leaves a vertex, by key, of a line
the cell lies outside of (`outside`: the cell reaches no more than the
touch onto the line's face side, and the line may lie any distance past
it), onto that line's face side, its stored end there meeting that
line's enclosure, from that line's bound on its face side.
It rests on the joint concession, as `run_on` does. With it, the
notched half donut traced above embeds at `Interval` in every pose at
the default ε and at 1e-6, and in every pose but the mirrored at 1e-12,
and its row's pin is narrowed to that. A joint whose other line the
cell does not lie outside of, or whose edge leaves the vertex into the
cell, is read as before, from the joint's enclosure; the row stays open
for those.
