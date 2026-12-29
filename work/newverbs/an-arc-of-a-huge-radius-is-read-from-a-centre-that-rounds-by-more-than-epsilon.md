---
id: an-arc-of-a-huge-radius-is-read-from-a-centre-that-rounds-by-more-than-epsilon
kind: issue
title: releases_along reads an arc of a huge radius from its centre, whose rounding can be more than ε
status: open
opened: 2026-12-27
priority: P1
cost: M
parent: a-body-is-certified-to-release-along-a-pull-direction
---

`Scene::arcs_depth` (`crates/topo/src/release.rs`) reads how far one shadow
goes past an arc of another from the arc's centre: `(y − c)·n − r`. At
`f64` that is right only to the rounding of a length of `r`. So a true
overlap of more than ε can read as less, and the answer could be a wrong
`Proven`. No part was found where it is one.

Half a unit in the last place of `r` is ε from about these radii, and a
few roundings add up a few times sooner:

| ε | radius |
|---|---|
| 1e-6 | 9e9 m |
| 1e-9 | 9e6 m |
| 1.37e-12 | 1.2e4 m |

On intervals the reading is enclosed, rounding and all. It is wide there,
and the part is left undecided.

**Such an arc is easy to make**: a sketch makes one from three points
almost in a line, or from a bulge near zero that is not zero. An outline
whose arc is off its chord by about ε is refused when the body is made,
and one that is off it by far less is not. At ε = 1e-9 an arc on a chord of
1 m builds up to a radius of about 1e5 m, and again from about 1e9 m.

What was tried: a post over a hole of its outline, one side of each an arc
of 1e3 to 1e15 m on a chord of 1 m, the post 3ε or 8ε over that side, as
drawn and turned, at the three ε, on `f64` and on intervals. Of those that
built none was `Proven`. (At 1e-9 the intervals stopped at 1e5 m, where a
body was refused.)

**The probe `convex_arcs` of the review of the shadows' outline
(`arc_draws` in `review_outline_probes.rs`, on the branch
`newverbs/review-outline-probes`) prints a false "WRONG proven" on such an
arc.** Its own reading of whether a point is in the outline takes the
centre of the arc too, and loses it to rounding. With the side read as
straight the overlap in the eight parts looked at is 0.1ε or less. Do not
trust that line for an outline that has a bulge of about 1e-16.

## Owed

The reading taken from a point of the arc, and not from its centre: with
`m` on the arc, `(y − m)·n` less how far `m` is below the arc's crest that
way, which is of the size of the part. Or an arc whose radius is past what
ε allows left to be read as the other curves are. With it a row at such a
radius, held to an oracle that reads no centre.
