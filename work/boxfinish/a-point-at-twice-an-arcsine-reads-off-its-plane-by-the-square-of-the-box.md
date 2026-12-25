---
id: a-point-at-twice-an-arcsine-reads-off-its-plane-by-the-square-of-the-box
kind: issue
title: The sine and cosine of an arcsine's multiple are not written in closed form, so a point where a circle meets a plane reads off that plane by the square of the box
status: dispatched
opened: 2026-12-25
priority: P1
cost: M
branch: boxfinish/the-sine-and-cosine-of-an-arcsine
refs: [a-circles-closed-foot-leaves-a-second-order-remainder-in-its-gap-over-a-box]
---


`curve_face::circle_roots::harmonic_roots_as` writes every root of a circle against a plane or a wall
as `φ₀ ± 2·asin(√(|near|/swing))` (`roots::arc_past`). The symbolic tier folds `sin` and `cos` of a
multiple of an `atan` (rule D, `crates/geom-core/src/sym/trig.rs`) and of no other inverse function. So
the point at such a root is not seen to lie on its own plane, and over a box it reads off it by about
the square of the half-width.

**Measured** 2026-12-25 on main `dd5bc9d18e`, ε 1e-9, `Sym<Interval>`, one length boxed, drives of one
leaf through `editor_core::drive::drive`, the first undecided reading of −, ∩ and ∪, which agree at
±1e-3. The forms are the shape report's.

| pose | reading | over ±1e-3 | over ±1e-4 | the form |
|---|---|---|---|---|
| a box 2 × 2 × 1 at the origin and a ball of radius 0.5 centred at (1, 0.9, p), its pole along z, p = 1.2 boxed | `VertexFaceRead::Plane` | ±3.34e-6 | ±3.33e-8 | `u − ½·cos(2·asin(√(½ − \|u\|)))`, u = p − 1: that is `u − \|u\|` |
| two rods of radius 0.5 and length 2, axes p = 0.6 apart, p boxed, one 0.3 higher | `ContainRead::CurvedCarrier` | ±9.89e-6 | ±9.84e-8 | a rim point at `atan2(0, p) + π ± 2·asin(…)`, its distance from the axis less the radius |
| a ball of radius 1 and a square tube (0.4 outside, 0.2 inside) through its middle along x, the tube's height boxed about 0 | `VertexFaceRead::Plane` | ±1.25e-6 | not run | not read |
| the same, the tube's bore boxed | `VertexFaceRead::Plane` | ±1.11e-6 | not run | not read |

At ±1e-6 the ball in the box stops on `SpanRead::EndChord`, `[0, 2.6e-9]` four times, whose form mixes
`4·asin` with an `atan2`. The parallel rods stop there on `SectionLimbRead::HullSup`, `[0, 8.4e-6]` for −
and `[0, 9.0e-6]` for ∩ and ∪, with the same `2·asin` and `atan2(0, p)`.
All four poses build at `f64`, and none certifies at ±1e-3 or, of the first two, at ±1e-6.

**What is owed.** For φ = asin X, φ is in [−π/2, π/2] wherever it exists, so `sin φ = X` and
`cos φ = √(1 − X²)`, and halves and multiples follow as they do for `atan`. By the forms above that
leaves `u − |u|`, so the magnitude has to go as well: where `|near|` is written by a caller that has
decided its sign, the caller can write the signed number.

**The `atan2` rule is not it.** The prototype of
`work/boxfinish/a-circles-closed-foot-leaves-a-second-order-remainder-in-its-gap-over-a-box.md` moved no first
stopper of nine poses at ±1e-3 or five at ±1e-6.

## One unit of three parts (2026-12-25)

1. The closed form of `sin` and `cos` at a multiple of an arcsine, beside rule D's for `atan`.
2. The sum `φ ± 2·asin` split before the closed form is asked. Rule H takes only the turns of π off an angle.
3. The rule for `atan2` of
   `work/boxfinish/a-circles-closed-foot-leaves-a-second-order-remainder-in-its-gap-over-a-box.md`,
   with its premise written by the construction and read off no box.

They land together: none certifies a document measured here alone. The prototypes of the three, the third
with its premise read over the box, certify the box and the ball over ±1e-6 for −, ∩ and ∪.

**Review: DUAL tier, letter M.** A wrong fold is a false certificate in every document that reaches it.

**Whose `|u|` it is.** The ball's is `Conic::belly_along`, `R − |D|`, which `nearer_by_belly` puts for the
extreme nearer the plane. The cone's of
`work/boxfinish/a-box-and-a-cone-certify-at-no-width-on-a-rims-envelope-and-its-belly.md` is the radius
that `plane_cone_section_read` writes, `|gap/c|·tan α`, past a decision of the gap's sign.
