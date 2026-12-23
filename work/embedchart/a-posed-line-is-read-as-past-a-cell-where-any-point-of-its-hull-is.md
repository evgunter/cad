---
id: a-posed-line-is-read-as-past-a-cell-where-any-point-of-its-hull-is
kind: issue
title: A sphere face read in a re-posed chart takes a boundary line as past a cell where any point of the line's hull is, and as the cell's side where the hull holds it
status: open
opened: 2026-12-23
priority: P1
cost: M
---

## Finding

Found by ONEROUND's orchestrator (2026-12-23), reading the
corner-readings unit's code (`oneround/corner-readings-cand` @
`7f6ae9ded1`) against the rule it lands under
(`crates/geom-core/README.md`, "What an enclosure lets a reader claim").
By reading only: no body is known to be read wrongly.

A sphere face is also presented in a chart whose axis is turned to a
circle of its boundary (`present_posed`, `crates/topo/src/injective.rs`).
A boundary line there is a hull of what its edge's points read in that
chart, and not an enclosure of one value. Two readers take a claim from
it that is true of some of those values only:

- `present_chart_in` puts the line in `outside` where its hull's FAR
  bound is at or past the cell's far side (`p.max(q) >= 0`). The cell may
  then be read as holding none of the face (`vacuous`), though the edge
  may run through it. A crossing confined to that part of the cell would
  be presented nowhere.
- `line_on_side` reads the line as the cell's side wherever the hull
  holds the side, though part of the edge may lie inside the cell.

A stored line is read by its near bound at both sites. What is dropped is
as wide as the hull; how wide that gets on a body is not measured. Main
reads both the same way, so the unit does not make this.

## Not known

Whether the joint concession, or the pose's own conditions
(`posed_extent`), already cover what is dropped, and which bodies refuse
if the near bound is read in a pose too.

## Done when

A posed line is past a cell, or its side, only where that is true of
every point of its hull, with the rows that rest on the poses still
green; or the README says what makes today's reading true.
