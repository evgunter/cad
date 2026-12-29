---
id: a-loft-cannot-end-at-a-point
kind: issue
title: A loft cannot end at a single point: every section is a profile with a loop, so a tip has to be drawn as a tiny outline
status: open
opened: 2026-12-29
priority: P1
cost: H
design: true
---

## What Ev asked

Ev, in chat, 2026-12-29: "another possible ux thing: can a loft go to a single
point, rather than a loop?"

## Today

No. A loft's sections are all profile nodes, each with a loop: `first`, then
`LoftSection { profile, station }` (`crates/editor-core/src/node.rs`). There is no
way to name a point as one, in the Loft tool or in the document.

Part of a loft can come to a point already. Two struts that share a corner of
a section have a wall between them with that corner for its rim, any number of
them at one vertex (`crates/sweep/README.md`, "A wall that comes to a corner").
A tip is the case where *all* of a loop's struts do so, which that page leaves
out: the order of the struts is settled only where "no section holds them all
at one".

What an author can do instead: draw a tiny outline at the tip, which leaves a
small flat there; or, for a round section on its axis, revolve a triangle.

## Wanted

A loft whose first or last section is a point: a pyramid from a polygon, a cone
from a circle (oblique where the point is off the axis), a spike from any
outline. No cap at that end, one vertex, and every wall a triangle or a piece
of a cone.

## To settle in the work

This looks like a design question, so it goes through the fork procedure
before it is built.

- **How the point is written.** For instance a section that is a point with a
  station, or a point datum the loft reads, so that it can be placed by
  mates and dimensions.
- **The match.** With every strut at the point, the other section alone gives
  their order, so none of the three matches has a choice to make there: every
  vertex goes to the tip.
- **Names.** The end has a vertex where a cap and its rims were, and an edit
  from a loop to a point drops theirs.
- **More than two sections.** At v-degree 1 the walls are what is built today.
  At 2 or more a corner for a rim refuses (`CornerRimDegree`,
  `work/loftmatch/a-wrapped-loft-needs-walls-whose-rim-is-one-point.md`), so a
  smooth nose through three sections waits on that.
- **Holes.** A hole that runs to the tip meets the outer wall there, so a
  section with holes refuses, or its holes need an end of their own.
- **A point between two sections** (an hourglass) pinches the solid at one
  vertex, and should refuse.

What the finish makes of a tip isn't known. Lofts with walls to a corner are
refused beside it today
(`work/embedgate/two-walls-of-a-loft-beside-a-walls-point-refuse-departure.md`,
PR 12116), so ask it first with a pyramid and a cone built by the kernel's
door.

**Done when** the Loft tool takes a point for an end, a square and a circle
loft to one, on the axis and off it, and each is a finished body that meshes
watertight with the volume of a third of base times height.

**Band.** P1: Ev met it while using the viewer. If it was only a question, P2.
