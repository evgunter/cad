---
id: a-clips-edge-end-a-rounding-wide-at-interval-reads-as-reaching-the-cell-past-it
kind: issue
title: at Interval in a turned frame a clip's edge whose end's enclosure lies a rounding past the cover's few_ulps reads as reaching the cell beyond that end, so the wall cell there refuses Local at every depth
status: open
opened: 2026-12-02
priority: P1
cost: M
---


## Finding

From `embedchart/clip-end-cover` (the reach reading, `meets` in
`crates/topo/src/injective.rs`), measured on
`embedchart/clip-end-cover-measure`.

The body row
`self_intersection_proves_injectivity::a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose`
(the full-turn collar `ρ ∈ [0.5, 1.5]`, `y ∈ [1, 2]` united with the
wedge `ρ ∈ [0.3, 0.9]`, `y ∈ [0.5, 1.5]`, a quarter turn) holds at
`f64` in all five poses and at `Interval` in four. **Turned about a
generic axis, at `Interval`, it refuses** `Uncertified { Departure }`,
wall `1v11` against plane `12v1` across `19v1`, at depth 40,
`split:unpresented`: the wall `Local` at `present_chart_in`'s
`!sides_are_the_faces(..)` return in the cell `u ∈ (0, 3.07e-3)`,
`v ∈ (−3.4e-15, 9.8e-4)`, beside vertex `6v3`.

The wall's one clip there is `YLo` at `v = 0`, whose edge (an arc of the
wedge's floor) runs `u ∈ [1.5707963267948926, 6.283185307179592]`: its
end at the collar's seam, a turn past `u = 0`, is an enclosure `6e-15`
past `2π`. Moved a turn back it reaches `6e-15` into the cell, beyond
the cover's [`few_ulps`] (`1.8e-15` there), so `meets` reads the edge
as reaching the cell, the clip is taken, and its edge does not cover
the cell's side. As built (and at `f64` in every pose) the same end is
`2π` to the ulp and the cell past it is read empty. On main the pose
refuses at the same cell with or without the reach reading.

**Not told apart**: whether the arc truly reaches into the cell by up to
its enclosure's width (then `Local` is the reading's to make, and the
answer is the run-on at the seam's vertex, the edge ending where the
collar's seam does), or the enclosure is only the turned frame's
rounding of the arc's stored end (then the reach wants the end's own
vertex reading, by key, as the joint has).
