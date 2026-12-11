---
id: a-pole-read-in-an-arcs-plane-but-off-its-span-takes-circulation-plus-one-by-fall-through
kind: issue
title: a pole read in an arc's plane but off its span takes circulation +1 by fall-through, and a valid sphere face is refused its sense bit
status: open
opened: 2026-12-11
priority: P1
cost: E
parent: site-rounding-charges-owed-a-re-posing
rides_with: a-sphere-loops-cusp-and-a-pole-against-an-arc-are-decided-at-the-band
---


Reported by a designer weighing the sphere loop's cusp question
(2026-12-11), from a Python replica of the formulas. **Not verified in
the tree**: nobody has run it.

`geom_brep::props::curved::pole_against_arc` decides
`props_sphere_pole_plane` on the pole's height over the arc's carrier
plane, in metres. On a small circle that height is the pole's distance
to the circle times ρ/R (ρ the circle's radius, R the sphere's), so a
band on it reads "in the plane" a pole many bands clear of the circle.
When it reads Zero and the pole is decided off the arc's span,
`circulation(arc, Sign::Zero)` returns +1 by fall-through.

The replica: a unit sphere, a circle of radius 0.01, the pole 5e-5
inside the cap (height +5.0e-7, Zero at the band (1e-6, 1e-5)), the arc
the whole circle less a gap of half-width 2e-5 about the pole's foot.
The true image sweep is −4.76; the formula with circulation +1 gives
+7.80, which is 4π off. A loop holding such an arc (a keyhole or a
notched small circle near a pole) would read the wrong side; since the
reading is cross-checked against the sense bit, the likely symptom is a
false refusal of a valid face.

Not checked by the reporter: that `arc_point_margin` decides Negative at
that gap, and `classify_as`'s Zero arm.

**To do first:** build the body and run it. The re-posing both designers
of that question name for the neighbouring reader (the pole's signed
distance to the arc's circle, decided at the band) is the same meter
this site needs; the unit that question becomes takes this row if the
run confirms it. Shared ground: `props/curved.rs` is NEARPOINT's and
SPIRICARM's by `work.py territory`.

## Reproduced on main, 2026-12-11 (the `oneround/sphere-cusp` lane's report)

On base `0b4ea1f7`: `props_sphere_pole_arc::a_pole_a_few_bands_inside_a_notched_small_circle_reads_its_side`
(`crates/geom-brep/tests/props_sphere_pole_arc.rs`, on
`oneround/sphere-cusp-wip` at `72b9db5e`). Unit sphere, a small circle
of angular radius 0.01, the north pole 50ε inside the cap, a gap of
half-width 20ε (scaled to the run's ε). The truth is north left, south
right, so the loop encodes no side; the base reads
`boundary_material_sign = Ok(Encoded(Positive))`, the cap claimed
pole-free, and the complement's sense bit is falsely refused. The same
fixture with the pole 2e-3 inside (plane height definite) reads
`Unencoded`, which isolates `circulation(arc, Sign::Zero) = +1` as the
cause. Banded P1: a valid body is refused. Whether the same fall-through
can accept a wrong bit is asked of the lane. The unit fixes it by the
Zero arm leaving the circulation unread.
