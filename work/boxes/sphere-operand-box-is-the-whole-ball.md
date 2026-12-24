---
id: sphere-operand-box-is-the-whole-ball
kind: issue
title: A sphere face's operand box is the whole ball - the same per-kind box class the cone, cylinder and torus arms have left
status: closed
opened: 2026-09-06
closed: 2026-12-24
refs: [1907]
priority: P1
cost: H
---


## What

`FaceBoxRule::WholeBall` boxes every sphere face as the whole ball
(`boxes.rs`), reading nothing from the boundary — the class the
VERBS-GATE cone clip, the cylinder's `clip_to_boundary` and the torus
window (PR #1907) each retired for their kind. Named-and-deferred in
#1907's sweep with no file; this is the file. A sphere face's chart
window from its stored `Harmonic` images is the torus construction
with one channel (the sphere has no interior critical point in `v`
beyond the poles, which the walk's pole joint already handles).

## Home

CURVED — the operand boxes are the operand-reach lane's.

## Evidence from the split gate (REACH, 2026-10-02)

The split's carrier gate (`splitting/classify.rs` `carrier_gate`) is
reach-scoped since `reach/split-gate-refuses-a-whole-body-for-one-unarmed-face`,
and the whole ball made it useless for the very fixture that filed it:
a cylinder under a spherical cap (sphere radius 5/4 about `(0, 1/4)`,
cap `y ≥ 1`) cut at `y = 1/2` refused, because the ball spans
`y ∈ [−1, 1.5]`. The gate therefore boxes a sphere face itself
(`classify::gate_face_reach`): when `solid_contain::sphere_chart_trim`
pins a latitude window, the face lies in the zone between its two
extreme latitudes, and the box is `slab_extent` over that axial window
met with the ball. That is a split-local copy of the tightening this
row asks for, now with a side guard (a rectangle's boundary also
bounds its complement). Folding it into `FaceBoxRule` is its own unit,
`split-gate-sphere-zone-folds-into-face-box-rule`.

## Since `reach/split-gate-sphere-azimuth` (2026-10-06)

The rule's sphere arm is no longer the whole ball for the rectangle
class: a sphere face whose boundary is latitude rims and meridians, on
its rectangle's side, is boxed by that rectangle's own support
(`FaceBoxRule::SphereWindow`, `boxes::sphere_reach`), in both box lanes.
The ball is left for faces outside the class: a boundary circle tilted
against the chart (a plane's or another sphere's section that is no
rim), which `topo::sphere_region` reads for containment but no
box reads yet, and a ringed face.


The rectangle reading also gives up on three shapes inside the class,
each keeping the zone or the ball where a tighter box is sound (REACH
review of PR 4123, `probe_sphere_rect_sweep`, 844 sheets, 0 samples
outside any box):

- **A reflex loop.** An L- or U-shaped loop of rims and meridians is
  not its window's rectangle, and keeps the ball. The likely gate is
  the material-sign read in `boxes.rs` `sphere_window`
  (`boundary_material_sign`, an iso-rectangle reading), but this is not
  traced. Its box could be the union of its rectangles' supports.
- **A rim 1e-4 off a pole.** A face whose rim sits that close to a pole
  falls to the zone or the ball. The radial lever there (`ρ ≈ 0.014`)
  is far above the band, so the pole decisions should not take it. Which
  step of `solid_contain.rs` `sphere_chart_trim` or
  `chord_join::face_azimuth_window` gives up is not traced: trace it
  first.
- **A cap's strut that stops short of its pole.** On a face that wraps
  alone, `solid_contain.rs` `sphere_chart_trim` folds only its rims'
  levels and the poles its vertices reach. A one-rim cap whose strut
  ends short of the pole keeps the ball, though its side is known (the
  strut's tip). No valid body carries one (`ScaffoldingStrutVertex`).

## Since PR 6336 (BOXES, 2026-11-02)

`classify::gate_face_reach` is gone: the split gate reads `census::face_reach_in` for every face. (BOXES orchestrator)

**Re-cited (onedoor/carrier-and-window, 2026-11-03).** `chord_join::face_azimuth_window` is now `topo::chart_window::face_azimuth_window`.

## Since `cover-topo-faces` (2026-11-08)

The sphere arm of `topo::cover::face_cover` is the ball met with the
chart rectangle or latitude zone (`sphere_window`) and, along an aim the
census backstop reads, the pole-side cut (the former census-only
`held_reach_in`). What still stands is this row's three shapes: a reflex
loop, a rim `1e-4` off a pole, and a strut stopping short of its pole
keep the ball.

## What is left, since `boxes/one-chart-window` (2026-12-23)

A sphere face's cover reads the one chart window
(`cover::bounded_chart_window`) off its stored rows, so no class of
outline is asked for, and the three shapes above read a window: a reflex
loop the rectangle its images span
(`a_sphere_or_spindle_cover_holds_its_face`, "a dome less a sector"); a rim
near a pole its zone at any distance, since near a pole the azimuth is read
on a floor radius with the pole's cap hulled in; and a strut stopping short
of its pole its zone (`boxes`' strut-cap rows).

Left is a boundary circle **tilted to the chart**:

- **Across the ball's seam** the face covers its whole ball. Its loop runs
  the seam's strut and a tilted arc, so it closes in the chart, and which
  side the face is on needs the area under a projected image enclosed.
  `cover::signed_area` reads straight and harmonic images only. This is
  the common case: a ball a boolean cuts tilted to, or beside, its poles
  ("a ball cut tilted to its poles", "a ball cut beside its poles").
- **Seamless** (the rim winds the axis alone) the face reads the latitudes
  its projected image's chart boxes enclose, piece by piece: a rim at height
  −0.6 tilted 0.3 rad ends the zone at −0.828 where the face ends at −0.810.

The shape of a fix for the first: a bound on the area between a projected
image's piece and its chord, as `curved_piece_slack` gives a harmonic one,
which `Pcurve::chart_box` over the piece already implies.

## Closed

By `boxes/tilted-circle`: a loop's side is read off its images' rates, so a
ball cut tilted to its poles, or beside them, reads its window, and a
tilted rim's latitudes are read until each stretch stands within a 64th of a
radian of the image's own places, or has been halved eight times. Three
shapes still cover the ball, each on a row of its own:
`a-face-bounded-by-a-nets-image-covers-its-whole-carrier`,
`a-sphere-face-whose-circle-passes-through-a-pole-covers-its-ball` and
`a-face-a-few-ten-thousandths-wide-covers-its-ball`.
