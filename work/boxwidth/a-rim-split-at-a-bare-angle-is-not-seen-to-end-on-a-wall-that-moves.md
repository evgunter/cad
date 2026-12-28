---
id: a-rim-split-at-a-bare-angle-is-not-seen-to-end-on-a-wall-that-moves
kind: issue
title: A rim split at an angle that is no fraction of a turn is not seen to end on a wall that moves, so two discs so drawn union over no box
status: open
opened: 2026-12-28
priority: P1
cost: M
---

Two discs of radius 1 and height 1, the second at `(1.2 + s, 0.17)`, `s` in ±1e-6, each rim split in two at 0.3 and
0.7 rad: their union, subtraction and intersection refuse at `Sym<Interval>`, 6 of 6 level and lifted, on
`SectionLimbRead::HullSup`. Drawn as whole circles, or split from angle 0, they certify (6 of 6 each). The crossing
itself passes in all: the root is in closed form (`circle_roots::closed_roots`).

**What is missing.** The chord ends on a rim at the root's angle, and the split rim's frame is turned by its own start.
What is left open holds the sine and the cosine of

    −0.3 − atan2(y′/ρ, x′/ρ)

where `(x′, y′)` is the direction between the centres turned by 0.3 rad. The turn back is a bare number of radians, and
`sym/turn.rs` says that a rational number of radians stays in the symbolic angle. **The least identity**: for a rational
`q` and the angle `φ` of a direction, `cos(q + φ) = cos q · cos φ − sin q · sin φ`, and the sine likewise, with
`cos φ = x′/ρ` and `sin φ = y′/ρ`. The least expression was not run by itself.

**Two roads, not weighed.** That fold, in `crates/geom-core/src/sym/`. Or the reader that adds the arc's start angle and
then takes its sine again, which could turn the direction and not the angle.

**The half-chord's spelling matters here and nowhere else measured.** With `geom::crest_roots` as it stands (a select
between two arcsines) the six poses leave 84 readings of `HullSup` open. With the half-chord as `direction_angle` of its
two legs, `√(−lo·hi)` and `−(lo + hi)/2`, they leave 6, one a pose. Its rounding is no worse (3.1e-16 rad against
5.9e-16, by Python's `f64` against 60 digits). So whoever takes the first road should try the two legs with it.

A close neighbour: `a-circles-closed-foot-leaves-a-second-order-remainder-in-its-gap-over-a-box`, where a point's own
angle is taken and its sine read again.
