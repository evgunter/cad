---
id: a-tie-is-read-past-the-sheets-where-neither-faces-run-is-known
kind: issue
title: Where two tied faces leave a vertex and how far neither runs is known, an edge longer than both is still classed as if a wedge stood between them
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Left by `a-long-edge-over-a-tied-seam-is-named-by-a-wedge-that-no-solid-holds`
(PR 10991), whose cure reads two tied sheets only as far out as they run.

## What is left

`star::run::face_run` says how far a face runs along a corner's divider. It
gives `None` for:

- a whole turn's quarters (a slit's tip), which the walk does not ask it of;
- a curved edge that leaves the vertex itself, but for a circle in a planar
  face;
- an edge with no cover, null scaffolding among them;
- an edge whose meeting is not placed ahead of the vertex, over a box.

One known run is enough, since the least of the two sheets' is taken. Where
neither is known, `link::Cone::end_on_sheets` reads the side at the probe's
distance, as `main` did. A tie can then be read as a wedge of material, and an
edge's class, and with it a persistent name, can be wrong.

## What was tried (2026-12-25, ε 1e-9)

Two solids leaning into or off each other by under ε as far as they run, met,
cut and united with a tool 30 long over their shared corner, against the same
over flush solids. Each count is of pairs whose classes differ, of all drawn;
some refuse, the same ones either way.

| Pose | On `main` | With the cure |
|---|---|---|
| two stacked blocks, a convex corner | 64 of 480 | 0 |
| the same on an L, its reflex corner, three shapes | 52 of 1,440 | 0 |
| two walls with a hole drilled through both | 32 of 192 | 0 |
| a wall on a cylinder against a planar one | 32 of 192 | 0 |
| two such walls back to back | 32 of 192 | 0 |
| one in its socket | 24 of 192 | 0 |
| two discs, and two stadiums, stacked, at a point of the rim | 0 of 384 | 0 |

The reflex corners, the drilled walls and the last two pairs were wrong with a
first version of the cure, which knew a run only across a straight corner of a
planar face with straight edges. So `face_run` reads them now.

Not driven: a slit's tip, a cone's wall, and a corner where a spline or an
ellipse leaves the vertex. No wrong class is known at any of them.

## Done when

Each case of the list has a pose driven through a Boolean, and either reads as
over flush solids or has a run.
