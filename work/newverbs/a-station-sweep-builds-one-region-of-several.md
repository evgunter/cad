---
id: a-station-sweep-builds-one-region-of-several
kind: issue
title: The station sweep refuses a profile of several regions, though each region could only pair with itself
status: open
opened: 2026-12-26
priority: P2
cost: M
---

`sweep_body` skins one profile through a list of stations. A profile of
several regions refuses there (`ProfileRefusal::SeveralRegions`, asked by
`sole_region` in `crates/sweep/src/skin.rs`), with the recourse of skinning
each region from a profile of its own.

A loft refuses for a reason: which region of one section a region of the
next becomes is not said. The station sweep has one profile, so each region
can only pair with itself, and its refusal is a limit of what is built.

## What it needs

- `assemble` (`crates/sweep/src/loft.rs`) lays one `RegionLoops`, and
  `Lofted` holds one bottom and one top cap. Both become one per region, as
  `Extruded` and `PathSwept` hold them.
- The contact and clearance reads between walls are taken within one solid.
  Two regions' walls have to be held apart from each other as well, since a
  turning path can carry one region into another.

No document reaches this door today: `Node::Sweep` builds by
`path_sweep`, which takes several regions.

## Done when

A word swept through stations is one body with a solid for each letter, and
the *Not yet* on the station sweep in `crates/sweep/README.md` is gone.
