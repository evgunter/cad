---
id: a-posed-line-is-read-as-past-a-cell-where-any-point-of-its-hull-is
kind: issue
title: A sphere face read in a re-posed chart takes a boundary line as the side of a cell that lies whole inside the line's hull, though its edge may run through the cell
status: open
opened: 2026-12-23
priority: P2
cost: M
---

## Finding

Found by ONEROUND's orchestrator (2026-12-23), reading the
corner-readings unit's code against the rule it lands under
(`crates/geom-core/README.md`, "What an enclosure lets a reader claim").
By reading only: no body is known to be read wrongly.

A sphere face is also presented in a chart whose axis is turned to a
circle of its boundary (`present_posed`, `crates/topo/src/injective.rs`).
A boundary line there is a hull of what its edge's points read in that
chart, and not an enclosure of one value.

Two claims true of some of those values only are gone: such a line is past
a cell, and is a cell's side at its own near bound, by the rule a stored
line is read by, true of every value. The slow rows of the two crates pass
so at the default ε, with no body lost.

What is left is the rule's other half. `line_on_side` reads a line as a
cell's side where the cell lies whole inside its enclosure. For one value
that says the line and the side are one to the enclosure's width. A hull's
edge may instead run from one side of the cell to the other.

## Not known

How wide such a hull gets on a body against the least cell the walk
reaches, and whether the pose's own conditions (`posed_extent`) keep a
cell out of it.

## Done when

A cell inside a posed line's hull has it as a side only where that is
true of every point of the hull, with the rows that rest on the poses
still green; or the README says what makes today's reading true.
