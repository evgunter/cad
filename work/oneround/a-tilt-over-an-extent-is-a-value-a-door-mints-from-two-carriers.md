---
id: a-tilt-over-an-extent-is-a-value-a-door-mints-from-two-carriers
kind: issue
title: The All door's tilt bound waits for a tilt a door mints from the two carriers it reads, read at a site the extent derives
status: open
opened: 2026-12-11
priority: P1
cost: H
---


Found by both reviews of PR 9004 (`oneround/claim-types`, head
`ff9177a077`), and taken out of that unit (its fix list, D1).

The approved text has two bounds over a cover (`crates/geom-core/README.md`,
"Float rounding", the consumed-extent bullet): the cover's own range of
the stand-off, and, coarser, a datum read at a site plus the tilt times
the cover's far distance from that site. `geom_brep::claim::all_as` builds
the first only. The second was built at that head as `claim::Tilt`, a
caller's closure returning a datum and a rate, and is not a door:

- **A caller's numbers make either All claim.** `(0, 0)` made an
  `AllZero` over the hinged slab at `k = 50` (its far side 50ε off its
  plane); `(1000, 0)` against the slab 1 above a plane made an
  `AllNonzero` with floor 1000, two bounds that do not meet decided on
  the interval read backwards. An honest first-order reading at a
  tangent point answered `AllZero` over a face standing 0.118 off a
  cylinder.
- **`over` moved a tilt-proved claim off the extent**: it checked a
  ball about the site, where the rate holds only on the cover
  (`probes-one.rs`, `rp1`: a ruling of a cone, then a stick 0.9 off the
  cone, accepted).

The reviewers' probes: `briefs/claim-types-review/probes-one.rs` (`rp1`,
`rp2`) and `probes-two.rs` on `oneround/briefs`.

## What the door is

- **A tilt is a value only a door mints**, from the two carriers it
  reads, with a private constructor; no caller hands a datum or a rate.
- **The claim door reads the datum itself at a site the extent
  derives**: a point the carrier's form fixes (an apex, a centre), or the
  middle of the extent's window along an axis (`Reach::foot_on`): the
  README's two, no third, none chosen by a caller.
- **Two bounds that do not meet are refused loudly**, never decided.
- **A claim proved by a tilt stands over a part only where the tilt's
  promise holds**: the cover, not a ball about the site.
- **Every arm is reached by a row through the public door.**

It belongs with the face-pair door of the parent row's scoping
(`a-definite-sign-over-a-face-is-levered-past-its-displacement-arm`),
the first unit that reads two carriers into a claim.
