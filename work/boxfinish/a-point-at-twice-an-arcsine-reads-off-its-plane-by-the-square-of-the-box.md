---
id: a-point-at-twice-an-arcsine-reads-off-its-plane-by-the-square-of-the-box
kind: issue
title: The sine and cosine of an arcsine's multiple are not written in closed form, so a point where a circle meets a plane reads off that plane by the square of the box
status: closed
opened: 2026-12-25
priority: P1
cost: M
branch: boxfinish/the-sine-and-cosine-of-an-arcsine
refs: [a-circles-closed-foot-leaves-a-second-order-remainder-in-its-gap-over-a-box]
closed: 2026-12-27
pr: 11896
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

They land together: none certifies a document measured here alone. The prototypes of the three certify the
box and the ball over ±1e-6 for −, ∩ and ∪, with the premise written and no value read. What they buy there, and on a
second document, is in the tables of 2026-12-27 below.

**Review: DUAL tier, letter M.** A wrong fold is a false certificate in every document that reaches it.

## The magnitudes: written signs help one pose and cost another (2026-12-25)

The ball's `|u|` over ±1e-3 is `Conic::belly_along`, `R − |D|`, which `nearer_by_belly` puts for the extreme nearer
the plane. The cone's was looked for in `plane_cone_section_read`, whose radius is `|gap/c|·tan α` past a decision of
the gap's sign. Both were written without the magnitude (`min(R − D, R + D)`, whose arm the tier reads; the
gap with its decided sign), and the direction's length with the sign its side decides where its other
component is zero as a function:

| written | box and ball ±1e-6 | box and ball ±1e-3 | parallel rods ±1e-3 | box and cone ±1e-3 |
|---|---|---|---|---|
| nothing, `ρ` the root | **certifies** | `VertexFaceRead::Plane` | not run | not run |
| the belly and the gap | `EndChord` ×4 | `ChordJoinRead::CarriedAtSeat`, `[0, 5.8e-6]` | `CarriedAtSeat`, `[0, 3.1e-5]` | `EnvelopeRead::Envelope`, as on main |
| these and `ρ` | `EndChord` ×4 | not run | `ContainRead::CurvedCarrier`, as on main | not run |

**Why.** Two readings of one `u` cancel where both hold `|u|` or both hold `u`. Other readers make a magnitude
that no construction decided: a distance is `√(u²)`, which the tier writes `|u|` (the rods' axes are one).
Writing the sign at one site parts it from those. So the unit writes none, and `u − |u|` is still what stops the ball
over ±1e-3, and the cone's `Envelope` holds a magnitude whose maker was not found.

## Plain rules with a dial of their own (2026-12-26)

The folds cost the die 52 s for 3.7 s when they were first timed. 50 of those were one reading of check 6's,
which walked a ball's seam out and back and asked it for a zero that no attempt proves; PR 11279 took the question away.
What is left is an identity that no attempt proves, asked again in each: the closed form is wider than the
atom, so the two kept-atom attempts paid for it twice more (`EnvelopeRead::MapResidual` on the tube's elbow). So the
folds are `SymRules::trig_of_asin`, on in the shipped rules and shut in the kept-atom masks. A zero that needs
a fold and a kept atom together is not proved.

**A quarter turn came in beside them**: `atan2(Y, 0) = ±π/2` for a `Y` with a sign by its form. A lane that searches
over a box traced a rounded corner whose arc starts at `min(atan2(r², 0), 0)` and found nothing to fold it. A radius
that is boxed itself has no sign in its form and stays as it was.

## What the folds buy (2026-12-27)

**Measured** at ε 1e-9, one leaf, release, on main as of PR 11768's head `9f0db1fcd5d` with PR 11740 at `12686d20248` and
the folds; "off" is the dial `trig_of_asin` shut, and nothing else.

| ± | box and ball, −, folds on | off | flared rod, folds on | off |
|---|---|---|---|---|
| 6e-7, 7e-7 | certifies | refused | not run | not run |
| 1e-6 | certifies | refused | certifies | certifies |
| 2e-6, 3e-6 | refused at 2e-6 | refused at 2e-6 | certifies | certifies |
| 4e-6, 5e-6 | not run | not run | certifies | refused |
| 7e-6 | not run | not run | refused | refused |
| 1e-5 | refused | refused | refused | refused |

∩ and ∪ of the box and the ball answer as − does, at 6e-7, 7e-7, 1e-6, 2e-6, 1e-5, 1e-4 and 1e-3. The rod is the document
of `a_flared_rod_certifies_over_a_box_on_its_radius`: a rod of radius 1 ± and length 2 with a 60° flare of tube radius 0.5.

**The box and ball at 6e-7, 7e-7 and 1e-6 answer alike without PR 11768**, on main `bc19e36a7b` with the folds alone (−;
at 1e-6 ∩ and ∪ too). On main `e3c2872b30` they did not: PR 10478 had placed a corner's divider beside the ball at an eighth
of a turn, which came in as `f64`'s number for it, and ±1e-6 was refused until the divider's turn was written as a share of the
whole one (PR 11820) and more besides. Which later merge took the rest away was not looked for.

**An eighth of a turn's cosine, read as `√2/2` where rule H reads `sin(π/6)`,** was needed on that earlier main and moves
none of the widths above on this one, so it is not in the unit.

## Closed (PR 11896)

The three parts landed as one, with the quarter turn. On main `883445cd422`, which holds PR 11227, one leaf at ε 1e-9:

| | main | with the closed forms |
|---|---|---|
| the ball in the box, −, ∩ and ∪ | ±5e-7 | ±1e-6 |
| the flared rod | ±3e-6 | ±5e-6 |

Past ±1e-6 the ball stops on `EndRunRead::At`, twice `u − |u|`. None of the four poses of the first table certifies at ±1e-3. What the closed forms
cost has rows of its own: `a-run-between-two-ends-is-halved-over-a-box-until-memory-runs-out` and
`the-wide-ring-attempt-asks-again-what-no-fold-of-an-arcsine-proves`.
