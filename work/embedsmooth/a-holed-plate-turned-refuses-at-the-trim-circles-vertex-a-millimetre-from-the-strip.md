---
id: a-holed-plate-turned-refuses-at-the-trim-circles-vertex-a-millimetre-from-the-strip
kind: issue
title: The holed plate turned or mirrored refuses a plane cell at its trim circle's vertex, Local against the hole's mouth torus, a millimetre from the strip line
status: closed
opened: 2026-12-02
priority: P0
cost: M
closed: 2026-12-03
---


Found by EMBEDSMOOTH lane split-arm while building
`the-clearance-split-is-not-told-which-certificate-arm-failed`.

**The body.** `band_mixed_rim_shared_supports::holes_beside_a_corner_build_in_one_call_as_in_sequence`'s
plate with the hole of radius `0.05` at `(0.849, 0.25)`, every edge
filleted at `0.05`, pinned in
`crates/sweep/tests/self_intersection_proves_injectivity.rs`
(`a_hole_a_millimetre_from_a_fillet_strip_is_embedded_in_every_pose`).
With the split following the face whose presentation failed, it is
`Embedded` as built and on non-dyadic coordinates. Turned about a
generic axis, turned and 100 units out, and mirrored across a generic
plane (rows completed), it refuses at both scalars, on main and on the
split-arm branch alike, on a pair the earlier trace did not name:

| pose | main `f64` | split-arm `f64` | split-arm `Interval` |
|---|---|---|---|
| turned / turned and 100 out | `Uncertified { Departure }` `1v1 × 14v5` across `3v5`, 12,012 / 11,991 | same pair, 11,157 / 11,155 | same pair, 13,117 / 13,263 |
| mirrored | same pair, 10,610 / 10,570 | same pair, 9,725 / 9,700 | same pair, 13,516 / 13,627 |

(default ε, `discharged / splits`, default depth and 65,536 pairs.) At
`1e-6` and `1e-12` the same pair refuses at `f64` in these three poses.

**`14v5` is a torus, not the strip's cylinder.** It is one of the two
half-turn tori of the hole's mouth fillet (both chart coordinates
angular, `u ≈ π`, `v ≈ 3π/2` at the trim), and `3v5` is the trim arc it
shares with the top plane. The quarter-turn section of
`three-fillet-bodies-embedded-at-f64-refuse-at-interval-on-pairs-untraced`
read `1v1 × 14v5` as the as-built pair re-keyed; it is not.

**Where it stops (traced, temporary prints, removed).** The hole is
drawn as two arcs (`holed_plate`, vertices at `(x ± r, y)`), so the
plane's trim circle has a vertex at `(0.949, 0.25)` where the two mouth
tori's arcs meet tangentially, `1e-3` from the strip line `x = 0.95`.
In the turned pose the plane is `Err(Local)` in all 997 visits of
`1v1 × 14v5` that reach the presentations, the torus presented in each.
The deepest plane cells sit at that vertex, `u ∈ (0.949072, 0.949536)`,
`v ∈ (0.24976, 0.25029)`, whose ball holds the other torus's arc as
well as `3v5`; no smaller plane cell holding the vertex loses it. The
pairs that leave the vertex go to the distance test with the torus cell
still `1.2e-3` to `3.7e-3` across against a gap of a few `1e-4`, and the
depth floor (40 halvings shared by both cells) is reached. As built the
same vertex is passed. Why the turn costs more is not measured; the
likeliest reading is that a turned pose inflates each cell's enclosure
box (up to `√2` for a plane cell), about one more halving per cell than
the floor leaves.

Candidates, none tried: a reading of a plane's corner where two tangent
arcs meet against a face sharing one of them (EMBEDCORNER's
`a-corner-of-two-curves-is-read-as-no-run`, PR 8028, reads a plane's
corner of two curves; whether it reaches a corner whose second arc the
partner does not share is not measured), or a plane cell's ball taken
from its rectangle rather than its box.

## 2026-12-03: not reproduced on main's merge with the split (EMBEDSMOOTH lane split-arm)

On `embedsmooth/split-arm` after main's merge at `2f470b346d` (which
holds EMBEDCORNER's converging walls, PR 8029, and tangent pair, PR
8036) with the split also following a face presented with no zero while
its cell holds a shared edge, the turned and turned-and-100-out poses
are `Embedded` at `f64` at every ε (9,931 / 9,746 at the default). At
`Interval` they refuse `Budget(Depth)` on the plane against the strip's
cylinder `1v1 × 33v1`, not against the mouth torus: that is
`the-holed-plates-plane-against-its-strip-is-decided-at-the-depth-floor`.
The mirror image is now refused by tier 3's battery before the question
is asked (`work/pcert/tier-3-refuses-a-filleted-plates-mirror-image-with-its-rows-completed.md`).
No pose of this body reads `1v1 × 14v5` on this head, so this row has no
reproducing pose; left open for the orchestrator to close.

## Closed (2026-12-03, EMBEDSMOOTH orchestrator)

Not reproduced on main since PRs 8029 and 8036: the review of PR 8054 read main's tree without that PR, and every pose of the holed plate refuses on `1v1 × 33v1`, never `1v1 × 14v5`, at both scalars. What remains of the holed plate is on `the-holed-plates-plane-against-its-strip-is-decided-at-the-depth-floor`.
