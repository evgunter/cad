---
id: some-corners-of-an-opening-have-no-end-yet
kind: issue
title: some corners of an opened shell have no end yet
status: open
opened: 2026-12-25
priority: P1
cost: M
---

O4 *Opened* (`crates/geom-brep/README.md`) says how two walls end where they
meet at the rim. Three kinds of corner refuse at first:

- two curved walls that lean unequally to one side, since their two ends
  cross in a curve that has to be marched;
- a convex corner at a shallow angle, where the piece that the walls share
  runs `t / sin(angle)` along the neighbour's rim edge and past its end;
- a corner of three or more kept walls whose shared pieces disagree.

They are named here so that whoever meets the refusal finds the rule. How
many parts have one is to be counted on the random extruded parts of
`shell/side-opening`'s survey. If the first kind is common at re-entrant
edges, the simpler end there is a flat one in the plane square to the edge:
always buildable, and with a rim that stands twice as high in that corner
(`analysis/design-fork/shell-opening-corner`).
