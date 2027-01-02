---
id: a-ray-is-read-clear-of-a-curved-edge-at-a-closest-approach-nothing-shows
kind: issue
title: A ray is read clear of a curved edge at a closest approach that nothing shows is one
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## The finding

`solid_contain::curved_edges`'s `passes` carries a seed to the ray's closest
approach to an edge by alternating feet, `FEET` rounds of `Span::foot` and the
ray's own foot, and reads the point it ends at with `Span::read`. `Off` there
answers `Passes::Clear`: the ray passes clear of the edge.

That is true of the point. It is true of the ray only where the point is its
closest approach, and nothing shows that it is. A foot whose search admits
none is a seed (`geom::Foot::unsettled`), and the rounds go on from it as from
a foot, so the point they end at depends on whether feet were found. Over a
box or beside an oval's farthest point they can end elsewhere, off the edge,
where the ray passes within the band of it. Read clear, the edge marks no
graze.

Found by the review of PR 10502, by reading; no body is shown to misread. It
stood before that PR, which took the feet's admissions off the record and left
this reading as it was. The rays are attempts of the reader door, so the
admissions left no record before it either.

## What a fix owes

Clear from something that holds along the ray: the edge's whole span past the
band from the ray's near stretch, or the certificate of the pair's polish.
`work/onehome/a-ray-edge-closest-approach-is-a-second-spelling-of-the-pair-polish.md`
is the closest approach's own row, and a fix there may settle this one.

## What PR 11018 leaves (2026-12-25)

The place is found by tangent steps on the middles of the values, until only
rounding is left to go. It has settled where that cannot move the distance by
more than ε/20, and what it leaves open of the place goes with the passage. One
that does not settle is undecided, at every scalar. Over a box the search runs
from both ends of the seed's stretch too, and all three have to settle at one
place. A settled place is where the distance is stationary, and nothing proves
it the least.

- **What it cured.** With the feet, clean boxes wholly in band of an edge
  read clear of it where every sampled member met it: 674 of 6,088 on a 10:1
  ellipse, 2,488 of 6,280 on a thin one, 344 of 1,224 on a spline and 344 of
  950 on a hairpin. In those draws none does now, on eleven carriers.
- **The members' places are first order.** They are one step of Newton's
  from the box's one place, the edge's curvature in it. The step leaves out
  how the slope changes over those places, by the square of the box, and
  nothing bounds that.
- **At a sine of about the root of ε over the edge's radius, two places become
  one** (the third read of the PR). A box's middle can settle there where its
  members go elsewhere or nowhere, so `passes` alone read a box met, at an advance,
  or clear, where a member read another thing. A box is asked now whether each of its
  members' steps shrinks to nine tenths, over twice as far as their places lie. In
  182,000 boxes on eleven curved carriers, two fifths of them within a factor of 6
  of that sine, the clean boxes that hold a member which differs fell from 1,957 to
  34, 9 of those read clear, and the boxes whose advance misses a member's by ε from
  535 to 20. **Those are not cured**: 12 of the 34 are on
  an arc of radius 200 ε, and 5 of 814 clean boxes on splines hold one. No whole ray is
  known to reach one.
- **Two places that both settle are not told apart where the seed's stretch
  reaches only one.** A ray that passes an edge twice, the nearer time
  beyond the stretch, reads the farther place. No whole ray counted
  against the truth is wrong for it.

- **On a creased or cusped spline the search can start from a wrong foot.** A
  foot sought from the middle of the spline can stay at the wrong place, and a
  ray through the edge then reads clear: 7 of 400 on a creased one and 67 of 400
  on a cusped one, where main had 52 and 99 (the second review of the PR, one
  edge at a time). No body is known with such an edge between two faces that
  read their own crossings.

## Boxes that main certified and this does not

Of 22,650 poses of whole rays about circles, ellipses and spirics of 17 bodies, each tried as a box of
the aim ±0.001 to ±2 ε at ε 1e-9, 3,467 certify at some width where main (ab736d73a7e) certified at none, and
these five go the other way. Every one is of a circle, and its width on main is far under one that a
drive needs. **No body there has a spline edge**: the one that was tried
builds at `f64` and not over a box (`GermSectionUnbuilt`, two cylinders).

| edge | sine | main's greatest width | what is left open now at ±0.001 ε |
|---|---|---|---|
| a cylinder's rim (radius 0.5, height 1) | 2.3e-2 | ±0.01 ε | the search settles at no one place from three starts: `CarrierRead::Gap` with no margin |
| an arc's end on a block with a rounded corner | 7.3e-3 | ±0.001 ε | the ray itself, at `f64` too: `SideAtInfinityRead::Vertex` at 6.55 ε, a corner of the block |
| an edge beside a concave wall | 2.1e-3 | ±0.001 ε | as the cylinder's |
| a lens 0.01 thick | 1.25e-4 | ±0.001 ε | `SideAtInfinityRead::Order`, 0 to 14.7 ε: which of two crossings is first |
| a lens to a point | 3.1e-2 | ±0.001 ε | as the cylinder's, open at ±1e-6 ε already |

| edge | from | the ray |
|---|---|---|
| cylinder | (0.11980889548785406, 0.4854336433792352, 0.9999999888552079) | (-0.9678102145437548, 0.2509001734615361, 0.01981140029737142) |
| block | (0.7999999932203381, 0.9999999937621219, 0.9999999979565881) | (-0.9999733771434868, -0.003594367297684591, 0.006350238419091662) |
| concave wall | (6.332367823331084e-9, 1.0000000085250669, 1.2941015175049003e-8) | (0.7252659035024029, -0.6884675312605589, 0.0013518937955831203) |
| lens 0.01 thick | (0.3144004573659391, -0.008622582959485323, 1.2142835146844818e-8) | (0.9998892669777718, -0.014880848864199535, -0.00011882649167386607) |
| lens to a point | (1.000000004297192, 1.5376280726343926e-8, 0.9999999999812235) | (0.620994194521035, 0.7832612568368928, 0.029462075783319008) |

Each box moves its ray's start along one axis: the first and fourth along -z, the second along y, the third
along (0.69, 0.72, 0), the last along z.

**To cure**: the first, third and fifth. Over a box the search runs from the middle and both ends of the
seed's stretch, and asks that all three settle at one place, as near as what each leaves open. Here they
settle further apart than that. With that question left out all three certify again; without the
question about the members' steps they do not. It cannot just go: without it a box about two places settles
at one (`a_box_of_seeds_whose_middle_settles_is_still_at_neither_of_two_places`).

**Open: the bound holds on one side alone.** `Search::closes` asks that the share of the way that a step leaves
be at most 0.9. A share under -0.9 passes, and there the step goes past the place by more than nine tenths of
the way, so those steps need not shrink either. The sine is about that of the side that is asked, with the ray on the
other side of the edge. The foot rescues some. Not measured: of the 34 boxes left, how many hold a member whose
share is under -0.9, and, if most do, what the bound on both sides costs in certified rays.

## What a proof would take

A proof would take two things: a bound on the edge's curvature over the
stretch (closed forms have one, a spline its hull), so that no other place
of the stretch is nearer; and the rest of the span shown past the band, as
the pair polish's certificate does.
