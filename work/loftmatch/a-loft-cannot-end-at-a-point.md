---
id: a-loft-cannot-end-at-a-point
kind: issue
title: A loft cannot end at a single point: every section is a profile with a loop, so a tip has to be drawn as a tiny outline
status: closed
opened: 2026-12-29
priority: P1
cost: H
closed: 2026-12-29
branch: loftmatch/loft-tip-document
pr: 12292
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

## The design

`crates/sweep/README.md`, "How a loft ends". What it leaves to the work:

- **The document's form.** An optional point before the first outline and one
  after the last, each with a station (`StationMove`s), beside the list of
  outlines, which may then be one. A strut has one end for each outline and
  none for a point.
- **Not a loop with one place.** A loop whose struts all meet at one vertex
  still has the loop to go round, and which gap carries it is undecided
  (`WallsUndecided`). A point has no loop, so it stays out of the order of the
  struts, and the kernel holds the two as different values.
- **One outline and a point has no pair to match**, so `in_order` and `wrap`
  both build it, `wrap` for a concave outline too. The Loft tool hides the
  match's row until there are two outlines.
- **v-degree 2 or more** builds where every outline gives a wall one row of
  weights (polygons, circles cut alike), which the point then takes. Elsewhere
  it refuses `CornerRimDegree` and waits for
  `work/lathe/a-lofts-refined-arc-sub-walls-crease-between-their-sections.md`.
  The lily's leaves (`demos/tour/src/lily.rs`), whose tips are small lenses
  only for want of this, are of that second kind.
- **Refusals that say what to do**: on the wrong side of its outline, put the
  point at the loft's other end. Beside a hole, loft the outline without it and
  cut it with a loft of the hole to a point of its own.
- **An edit that drops an outline from a list of struts** can leave two struts
  that are one. The tool that makes the edit drops the double.
- **The tool's first point** stands a step above the outline beside it, over
  the middle of its box, as three slides.
- `docs/KERNEL-VERBS.md` loses its row "Loft to a point".

## What was measured

Two scratch builds that make the last section one point (`f64`, the default ε,
2026-12-29; the patches are kept with the fork's reports):

- **Main's finish passes every one**: over a square, a triangle, a concave L, a
  circle, a lens and a stadium, the point over the outline and off it, and
  through a second outline first. Volume right to about 1e-14, mesh watertight.
- **`topo::clearance::embedded` refuses them all at v-degree 1**, which the
  finish does not ask yet. The pyramids whose walls are stored as planes pass
  it in under 0.2 s. So PR 11433 (flat walls as planes) and
  `work/embedgate/two-walls-of-a-loft-beside-a-walls-point-refuse-departure.md`
  (cones off their axis) come before that gate, or it takes these bodies away.
- **A Boolean that cuts the point off refuses**, as any wall that comes to a
  corner does
  (`work/restfront/a-spline-wall-cut-clear-of-its-collapsed-side-refuses-at-rest.md`).
- Not tried: Interval and Dual, another ε, STEP, a point at both ends, a tilted
  outline beside the point.

**Done when** the Loft tool takes a point for an end, a square and a circle
loft to one, on the axis and off it, and each is a finished body that meshes
watertight with the volume of a third of base times height.

**Band.** P1: Ev asked for it, and approved the design on 2026-12-29 (PR 12194).

## Closed

Built in two PRs, the kernel (12269) and the document, Python and the Loft
tool. What is left is on rows of its own: an outline with a hole beside a point
(`work/loftmatch/a-loft-of-an-outline-with-a-hole-to-a-point-is-not-built.md`),
and the *Not yet* list under "How a loft ends" in `crates/sweep/README.md`.
