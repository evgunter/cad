---
id: a-screw-sweep-builds-one-region-of-several
kind: issue
title: A screw sweep refuses a profile of several regions, since nothing asks whether one region's turns clear another's
status: open
opened: 2026-12-26
priority: P2
cost: M
---

`screw_sweep` refuses a closed profile that bounds several regions
(`ScrewSweepError::SeveralRegions`, asked by `one_region` in
`crates/sweep/src/screw.rs`). An extrude, a revolve and a path sweep each
build one solid for each region.

## What it needs

- **The walls' clearance** (`walls_apart`). A section across its axis is
  read whole against itself, which holds two regions apart already. A
  section beside its axis is read against its copy one climb on through
  its outer loop alone, since that loop is connected. Two regions are not:
  one can stand several climbs up the axis from the other, so each pair of
  outer loops has to be read at every climb that their heights reach. A
  small region can also land whole inside a larger one with no two walls
  meeting, so containment has to be asked as well.
- **The body** (`assemble`). It lays one near end and one far end, and
  `ScrewSwept` holds one of each. Both become one per region.

A thread of several starts is one outline (`ScrewSection::Around`), and
does not wait for this.

## Done when

Two bars side by side across an axis twist into one body of two solids, two
wires beside an axis coil into one, and a pair whose turns run through each
other refuses.
