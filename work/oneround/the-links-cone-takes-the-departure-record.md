---
id: the-links-cone-takes-the-departure-record
kind: unit
title: The link's gathered cone, tangent fan, horn and apex lobe take departures, not vectors scaled by a lever
status: closed
opened: 2026-11-30
priority: P1
cost: X
points: 16
parent: unsourced-levers-await-a-source
branch: oneround/link-departure
closed: 2026-12-18
pr: 8333
---


The link's unit of the departure records program (named "not this unit" in `a-sector-bound-is-a-departure-record-not-a-scaled-vector`'s brief). The link still takes a bound as one vector scaled by a lever: `topo::census`'s `departure` (the seam, named temporary there: the record's direction at the old lever, a line's chord or a curve's extent from below) feeds `TangentFan::Corner`'s `d0`/`d1` and `ApexLobe.ends`; `link::second_order::reach` reads a scaled vector's norm through the point door; `second_order::thorns`' `along(d, l)`; `link` `fan`'s rim at `reach · 1.01 / cos(π/8)`, hand-written slack.

**Wanted:** the gathered cone, the fan, the horn and the apex lobe take `topo::star::Departure` (a ray of the cone is a real point or a departure read at both bounds); the census seam `departure` is deleted.

## Closed

Merged as PR 8333 on 2026-12-18 at 21:03:43Z (merge `ed3388a7af`), after
a concurrent pair's review, two dual delta reads and three fix passes; its
second-reviewer row is `docs/second-reviewer-log/rows/PR-8333.md`. What it
left: `the-booleans-cones-take-the-direction-picture` and the rest of the
departure-records programme on its parent row; PR 8972's decision 2
(`a-directions-side-of-a-faces-plane-is-levered-no-further-than-the-face-runs`)
and `the-crossing-note-clears-on-a-stretch-that-misses-the-face`, both
opened on this merge; and U9 of the re-posing census
(`a-spans-projection-is-read-from-its-own-start-and-charges-nothing`),
dispatched on it.
