---
id: a-clips-edge-end-a-rounding-wide-at-interval-reads-as-reaching-the-cell-past-it
kind: issue
title: at Interval in a turned frame a clip's edge whose end's enclosure lies a rounding past the cover's few_ulps reads as reaching the cell beyond that end, so the wall cell there refuses Local at every depth
status: closed
closed: 2026-12-05
opened: 2026-12-02
priority: P1
cost: M
pr: 8328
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

## Mechanism (both reviewers of PR 8046, traced)

The two readings above are told apart: the arc's true end is `2π`
(the collar's seam), and only its enclosure reaches into the cell.
`meets` (`crates/topo/src/injective.rs`) takes the span's ends
[`few_ulps`] in **at the cell's own values**, after the range has been
moved by a whole turn (`turned_copies`). The range was rounded where
it was stored, near `2π`, where `few_ulps` is `1.1e-14`; read against a
cell near `0` it is granted `1.8e-15`. So a range stored near `2π`
gets a sixth of the slack its own rounding needs at a cell near `0`,
and the turned frame's `6e-15` of rounding reads as reaching.

Review B's `M9` (`origin/embedchart/clip-end-cover-review-B`,
`896b6e74e`, measurement only: `few_ulps(TURN) − few_ulps(0)` more
slack on a periodic axis) clears this pair; the pose then refuses at
the ruling the wall shares with the wedge's other end cap (`u = π/2`),
`Uncertified { Departure }` again (measured on
`embedchart/clip-end-cover-fix-measure`, `TMP_M9`), so the slack alone
does not certify the pose.

**Why it is not fixed in PR 8046.** `M9` as written grants a turn's
scale to every cell on a periodic axis, whatever sheet the range was
stored on: for a range stored near `0` that widens the reach's
concession past its own rounding, which is the direction that reads
more cells empty. The sound form takes the slack at the scale of the
range's stored end, per copy: `turned_copies` would carry each copy's
own slack (the larger of `few_ulps` at the stored end and at the cell),
and `meets` read each copy against it. That changes the helper both
`meets` and `covered` read, so it wants its own rows (a range stored
near `2π` running `few_ulps(2π)` into a cell near `0` reads as not
reaching; one stored near `0` and read a turn up keeps `few_ulps` of
the cell) and the census door on the witnesses, not a line here. The
other answer the finding names, reading the end by its vertex's key
where it ends on the seam's vertex (as `joints` reads a joint), needs
no slack at all and may be the better one.

`covered` has the mirror case: a range stored near `2π` that stops
`few_ulps(2π)` short of a cell near `0` reads as not covering it. That
direction refuses, never certifies, and the same per-copy slack fixes
it.

The pin: `a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose`'s
turned `Interval` pose, re-pinned in PR 8046 to this pair: the bore's
wall against the end cap at its seam, across their shared ruling on
`u = 0` (`assert_refuses_at_the_wall_beside_the_seam`).

## Further evidence: the crossing rods mirrored and off the grid (EMBEDCHART, lane `embedchart/vertex-curves`, 2026-12-03)

`self_intersection_proves_injectivity::the_crossing_rods_booleans_are_embedded_in_every_pose_at_a_vertex_alone`
pins five bodies at `Interval`: `A ∪ B` and `A ∖ B` mirrored across a
generic plane, and `A ∪ B`, `A ∖ B` and `B ∖ A` built with both seams
turned `0.4`. Each refuses `Uncertified { Edge(_), Departure }` across
the mitre's ellipse, the mitre plane against `A`'s wall. At the floor
the mitre is presented (`Of(Curve(past))` or `Of(Curve(run))`) and the
wall is `Local`, stamped at `present_chart_in`'s
`sides_are_the_faces` guard. The other thirty-five bodies hold at both
scalars. Three of the five refused there on main as well; the
other two refused first at a vertex alone, which
`embedchart/vertex-curves` reads. This matches this row's shape (a wall
cell `Local` at every depth at `Interval` in a moved frame), but it is
not confirmed at the clip's end read.

## 2026-12-05: note from `embedchart/extent-sliver`

`clearance::boundary_of`'s `images` read each half-edge's two ends by
`pcurve.eval` at `(t0, t1)`, and those ends feed the cover and a clip's
reach. The extent unit
(`a-cell-just-past-a-curved-faces-line-keeps-a-sliver-of-its-extent-with-no-zero`)
meets the joint into a monotone row with the held line's end in
`extent_of` only; the same joint meet on the images likely closes this
row (an end read a rounding past its line by the moving row's looser
enclosure). Not folded into that unit.

Of the five crossing rods' legs this row's pin cites, `A ∪ B` and
`A ∖ B` off the grid at `Interval` are already `Embedded` on main
(`139954ba57`; GREEN's
`main-red-the-tilted-slab-corner-count-and-the-crossing-rods-interval-pin`,
PR 8236), and this unit moves `B ∖ A` off the grid to `Embedded`
(`the_crossing_rods_booleans_are_embedded_in_every_pose_at_a_vertex_alone`,
re-pinned there). `A ∪ B` and `A ∖ B` mirrored still refuse across the
mitre's ellipse and stay pinned to this row.

## 2026-12-05: design pair dispatched (EMBEDCHART)

Two Opus designers (`briefs/design-clip-end.md` on `embedchart/briefs`)
are weighing three candidates: (P) per-copy slack on the cover's touch,
(K) the clip's reach read from the end vertex's held chart point, and
(M) `extent_of`'s joint meet applied to `images`, now that PR 8306 does
not meet a disjoint pair.

## 2026-12-05: designed (K), dispatched (EMBEDCHART)

The design pair converged on K: a coordinate-line image's end at a
corner is the lift's meet, not `pcurve.eval` at its stored parameter.
That needs one definition of a coordinate line, which closes EMBEDWALK's
P3 `two-definitions-of-a-coordinate-line-lifts-corner-and-clearances-iso-of`.

The frame turn is not the cause: the end is
`[2π − 3e-15, 2π + 6.2e-15]` in every pose, and only the cell's `v` side
moves. The crossing rods mirrored are this row, read through
`curved_walls` → `beside_line`.

Measured under designer A's probe: the wedge is Embedded in all 5
poses, the rods mirrored are Embedded, and `a_nodes_corners_hold`'s
off-grid ∪ mirrored holds, with no regressions in 213 sweep and 3746
topo-lib tests.

The tie at `few_ulps(0)` is the touch's own comparison, read once; a
row pins it. P and M were rejected. The exact `angle_rate` slope lands
after K as its own unit
(`a-harmonic-rows-winding-slope-is-read-as-tau-k-over-tau-not-the-stored-k`):
before K it reddens two green rows, under K none.

## 2026-12-05: the wedge's pin moved by `embedchart/grid-on-line` (PR 8309)

The whole-turn window (W) moves this row's first witness:
`a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose`'s turned
`Interval` pose is `Embedded` on that branch, and is re-pinned there.
The collar's whole-turn wall faces now take the turn from the middle of
the widest gap between their lines (`1v11`: `u ∈ [5π/4, 13π/4]`, lines
at `0`, `π/2`, `2π`; `5v1`: `[π, 3π]`), not a window starting at the
seam. So the seam `u = 0`, where the wall's arcs end beside the end
cap's ruling, is a line inside the window, read on its turn-shifted
copy, and never the window's end cell. Main's refusal needed that end
cell; with neither the corner cut nor the slack drop, the move stays
(it is `within_turn` keeping the anchored turn), so it is W's anchor.
Every pair is certified by the unchanged readings over a window that
holds the face. `Embedded` is the truth: the collar `ρ ∈ [0.5, 1.5] ×
y ∈ [1, 2]` and the quarter-turn wedge `ρ ∈ [0.3, 0.9] × y ∈ [0.5, 1.5]`
meet transversally, and the body embeds in the other nine poses.

That masks the wedge as a witness; it does not fix the cause (an
arc's end read `6e-15` past `2π`, as reaching the cell past it), which
stands wherever a cell's side lies there. `embedchart/clip-end-k` also
re-pins this pose; whichever lands second reconciles it. The witness that remains is the crossing rods
(`the_crossing_rods_booleans_are_embedded_in_every_pose_at_a_vertex_alone`,
unchanged on that branch).

## The crossing rods under the joint's enclosure (EMBEDSMOOTH, PR 8821)

The certificate's door reads each use's chart ends as the joint's one
enclosure (`clearance::image_ends` over `Lift::joint_reading`: the
joint's point, the meet at a corner, hulled with both images' own values
there, as `crates/topo/README.md`'s lift row states for an enclosure
reader); K's `corner_or_map` is gone. The witness this row's evidence
names,
`the_crossing_rods_booleans_are_embedded_in_every_pose_at_a_vertex_alone`'s
`A ∪ B` and `A ∖ B` mirrored at `Interval`, reads `Embedded` under it,
with no pin. Not traced to the cell: whether the arc's end past `2π` is
met by the enclosure's map side or its meet is not told apart.

## Closed (EMBEDCHART, 2026-12-05)

`embedchart/clip-end-k` reads an image's end at a corner as the corner:
`clearance::boundary_of`'s images take each end from the lift's joint
points (`clearance::image_ends`, `Lift::joint_point`), and the lift now
sees a harmonic coordinate line (`Pcurve::coordinate_line`). At the
pinned cell (the bore wall `1v11`, turned, `Interval`) the floor arc
`4v3`'s end at the seam was its map's `[6.283185307179583,
6.283185307179592]`; it is now the seam ruling `37v1`'s held `u`,
`[6.283185307179585, 6.283185307179588]`, whose copy a turn back ends at
`few_ulps(0)` exactly, the touch's own bound, so the reach and the touch
read one value (`injective::corner_reach_rows`, gone since ONEROUND's
corner readings, 2026-12-24: neither reader holds that bound now). That cell was traced
before `embedchart/grid-on-line` (above) moved the wedge's window; the
crossing rods' `A ∪ B` and `A ∖ B` mirrored and `a_nodes_corners_hold`'s
last `Interval` leg hold too, each having refused at a wall's corner
sliver where a rim's end at a seam ruling was read through its map. On
the tree merged with PR 8309 the wedge times 1.1 at `Interval` refuses
instead, beside the wedge's hole, where only the rulings' map ends
covered the window's rounding past the rim; it is pinned there and
filed (`a-cylinder-windows-strip-past-its-rim-is-covered-by-no-edge-once-its-rulings-end-at-their-corners`, P1). Residue filed: the per-copy slack this row's
"Mechanism" names
(`the-reach-and-the-cover-grant-few-ulps-at-the-cells-scale-on-a-periodic-axis-where-the-sheet-reads-a-turns`),
the line moved a turn and back
(`a-line-a-deck-moved-is-wrapped-back-to-its-cell-through-two-roundings-of-a-turn`),
and `on_cell_side`'s raw cell
(`on-cell-side-reads-the-raw-cell-not-the-rectangle-clipped-to-the-extent`).

2026-12-09 (EMBEDSMOOTH, PR 8821): the tie K fixed is open again. The
reach now reads the joint's enclosure, which at the cell above holds
the floor's map past the seam, while the touch reads the seam's held
value; no current row reaches such a cell. Filed as
`work/embedsmooth/the-reach-reads-a-joints-enclosure-and-the-touch-its-held-value-so-ks-tie-is-open-again.md`.
