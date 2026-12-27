---
id: a-donut-and-drum-document-certifies-no-leaf-over-a-box-in-the-drum
kind: issue
title: A donut unioned with a drum certifies no box leaf: a box in the drum's radius stops at the pierce roots, and one in its height at a torus and cylinder germ section with no symbolic lane
status: open
opened: 2026-12-23
---

Found while building the torus gap's move form (2026-12-23). A small
document, a donut unioned with a drum whose axis stands parallel to its
own, builds at `f64`. A drive over a box of `±1e-9` or `±1e-6` in one of
the drum's lengths certified 0 of 64 leaves, on main `bee7a05b6`.

- **The drum's radius**: stops at `CurvedPierceEscalated`, at the pierce
  roots of an arc on a cylinder (`ArcCylinderRoots`).
- **The drum's height**: stops at `GermSectionUnbuilt` for a torus and a
  cylinder, because that section has no lane at the symbolic scalar.

Neither is the torus gap: its log over a box is the `f64` build's
(`the-torus-gap-sweep-logs-a-verdict-a-cell-so-a-box-parts-from-its-witness`).
The probe that built the document is not in the tree, and the box's own
looseness was not separated from the pierce roots' decision.

## Done when

Each of the two stops is answered or shown to be right for the box it
refuses, and a row drives such a document over a box in each length.

## It is not this document's alone (SECT, 2026-12-24)

A probe took one length as a box and ran the boolean at `Sym<Interval>`, at
the default ε (release build, main `ee432949322`):

| one length boxed | 0 | 1e-10 | 1e-8 | 1e-6 | 1e-3 |
|---|---|---|---|---|---|
| ball ∪ rod on its axis, the rod's radius | builds | builds | `ArcCylinderRoots` | same | same |
| the same, the ball slid along the axis | builds | pcurve `Envelope` | builds | builds | `Crossing(OnEdge)` |
| ball ∪ rod 0.1 off its axis, radius or offset | no lane | no lane | `ArcCylinderRoots` | same | same |
| torus ∖ brick (a `Spiric` rim), the plane's distance | builds | builds | `Coincidence(Section)` | same | `DescriptionUncertified` |
| brick ∖ brick, one slid | builds | builds | builds | builds | builds |

- **The first stop above is general.** A boxed radius refuses at the pierce
  roots of an arc on the cylinder (`ConicQuadricRead::SubSide`) from a box
  of about ε, on a plain coaxial rod, before any section is asked for. The
  enclosure it cannot decide is as wide as the box. So a curved boolean has
  no answer over a box of any practical width in a radius, and planar work
  has one at 1e-3.
- **The second stop comes after it**: an off-axis section has no lane at this
  scalar at any width.
- No design text that rules out the closed-form refusals was found. Whether
  a fitted section may answer over a box wider than ε was left open.

The probe is `box-probe-C.rs.txt`, and its report `box-check-C.md`, under
`analysis/design-fork/sect-ball-cylinder-latency/` on the branch of that
name. (SECT orchestrator)

## The same reading where nothing is as wide as the box (BOXFINISH, 2026-12-25)

A rod with a bell leaves `ConicQuadricRead::SubSide` open 28 times at `f64` and over a box alike. There
it is the walk's own cuts beside a tangency, tried and passed over, and no answer rests on them
(`work/boxfinish/a-tangent-pairs-walk-leaves-every-cut-it-tried-open-on-the-record.md`). The boxed
radius above is another case: its enclosure is as wide as the box. Which of the walk's readings it stops on
(a cut, or the root found) was not traced here.

## On a ball and a rod off its centre it is a cut that is tried (BOXFINISH, 2026-12-25)

A ball of radius 1 and a rod of radius 0.25 along x, p = 0.3 off centre in the plane of the ball's seam, p
boxed, main `dd5bc9d18e`, a drive of one leaf. The first stopper of −, ∩ and ∪ is
`ConicQuadricRead::SubSide`, `[-1.99e-3, 2.01e-3]` over ±1e-3 and ±2e-6 over ±1e-6. It is asked by
`half_angle::walk_the_turn` at a cut that its bisection tries, and not at the root. The residual there is
no identity: it does change sign over the box. So here what refuses is where the walk cuts.
