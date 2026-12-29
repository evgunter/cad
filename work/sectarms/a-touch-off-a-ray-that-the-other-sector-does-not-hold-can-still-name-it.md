---
id: a-touch-off-a-ray-that-the-other-sector-does-not-hold-can-still-name-it
kind: issue
title: A touching pair's On can still name a ray that the other sector does not hold, in two cases
status: open
opened: 2026-12-29
priority: P3
cost: S
---

## What

`spoken` (`crates/topo/src/boolean/recl.rs`) silences the `On` of a touching
pair's bound whose ray the other sector does not hold, since the bound is on the
other face's surface there and not on the face. In two cases such an `On` still
names its ray:

- **The other sector has both bounds `On`.** Met by a post cut on a slant beside
  a stub some thousand ε tall. Silencing it was measured there, before a sector
  on the touch throughout was read on the side that the glue recorded: 650 of 960
  operations built, against 666 as read, and 16 were lost, each refused as "surviving
  record with an On code". Not measured since. As read, all of those poses now
  build or refuse by a name.
- **The other sector has no `On`, and is on both sides of the touch**,
  `(In, Out)`. On no body known: it never comes up over the 960, the posts and
  the 90,700 operations of PR 12082's sweep.

## What would close it

Each case names only a ray that both sectors hold, or is shown to have no other
reading.
