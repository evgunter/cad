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
  223,000 boxes on eleven carriers, two fifths of them within a factor of 6 of that
  sine, the clean boxes that hold a member which differs fell from 1,957 to 56, 10 of
  those read clear, and none has an advance that misses a member's by ε, where 535
  had. **The 56 are not cured**: 4 to 7 of about 10,000 clean boxes on each of the
  arcs, ellipses and spirics, 13 on an arc of radius 200 ε, 5 of 814 on splines. No
  whole ray is known to reach one.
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

A proof would take two things: a bound on the edge's curvature over the
stretch (closed forms have one, a spline its hull), so that no other place
of the stretch is nearer; and the rest of the span shown past the band, as
the pair polish's certificate does.
