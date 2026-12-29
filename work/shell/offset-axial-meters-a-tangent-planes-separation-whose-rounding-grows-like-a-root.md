---
id: offset-axial-meters-a-tangent-planes-separation-whose-rounding-grows-like-a-root
kind: issue
title: solve_corner decides a plane's cut of a corner circle on the separation 2ρ·sinΔ, which a rounding u·amp in the plane's offset moves by about 2ρ·√(2u) near tangency, far past ε
status: closed
opened: 2026-10-13
closed: 2026-12-28
priority: P3
cost: E
---

Found by the class sweep of `pcert/cone-section-interval-beta`, which
fixed a `√(1 − x²)` read near `x → 1` in `chart_pcurve`'s cone arm. Not
measured here; this is the arithmetic.

## What happens

`solve_corner` (`topo/src/offset_axial.rs`, the one-meridian arm)
places a corner where a plane meets the corner's circle:

- `amp` is the plane's reach across the circle and `rhs` its offset, so
  the azimuths are `φ₀ ± Δ` with `cos Δ = rhs/amp`
  (`offset_axial.rs:1501`, through `clamp_unit`).
- `sin Δ = √(1 − cos²Δ)` (`:1502`), and the decision
  `offset_axial_azimuth` meters `separation = 2ρ·sin Δ` against the band
  (`:1503-1504`).

Near tangency `1 − cos²Δ ≈ 2(amp − rhs)/amp`, so the separation is a
square root of the plane's distance from tangency. `rhs` carries a
rounding of at least `u·amp` (more where the positions it subtracts
are larger), which moves `sin Δ` by about `√(2u)` there, and the
separation by about `2ρ·√(2u)`: about 4e-8 at `ρ = 1`, forty times
ε = 1e-9. So within about
`ρ·√u` of tangency the f64 verdict is the rounding's, and at `Interval`
the enclosure is that wide and escalates. Rewriting the root (for
example `√((amp − rhs)(amp + rhs))/amp`) does not help: the loss is in
the quantity, not the formula.

## What closes it

Decide transversality on the plane's distance from tangency
(`amp − rhs`, a length whose rounding is that of `rhs`) rather than on the
separation, or say why the separation is the right meter and add a row
at a plane within `ρ·√u` of tangency that shows what the verdict is
there.

A plane that touches the wall along an edge of the corner no longer reaches
this meter: `solve_corner` carries that corner's azimuth and reads the plane
there. What is left is a plane that cuts the wall close to tangency.

- 2026-11-02 — moved from OFFSET to SHELL by `git mv` when OFFSET merged into SHELL, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and OFFSET had fallen far under it).

**Closed 2026-12-28**, with
`a-smooth-joints-corner-refuses-on-a-gap-of-one-rounding`: one answer serves
both. Square to the axis the plane is a line and the corner's circle a
circle, so the azimuth is read as a profile's line and circle are. Where the
plane's distance from tangency, `amp − |rhs|`, is not past the band, the old
corner is carried and no separation is read. The separation is metered only
past the band, where the root of a rounding is no longer in it.
