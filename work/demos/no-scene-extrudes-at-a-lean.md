---
id: no-scene-extrudes-at-a-lean
kind: unit
title: No scene extrudes along a leaning direction (Node::Extrude's slide)
status: closed
opened: 2026-12-26
priority: P2
cost: E
closed: 2027-01-02
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). Every document extrude in the tour writes `straight()`. A raked fin, a skewed web or a splayed leg would lean. A leaning disc refused at the time of the audit, so the outline is straight-sided unless PR 10812 has landed.

## Read 2026-12-26 (lane `small-scenes`): no free scene has a place for it

**The door works at the first try.** From Python, a stool with a 0.36 m square top and four 0.04 m square legs, each `Node.extrude(leg, -0.42, slide=(±0.06, ±0.06))` and unioned with the top, builds, validates and meshes. It has 26 faces, and its volume is the sections' areas times the heights, 0.006576 m³, to rounding.

Weighed, of the scenes that no other lane held:

- **`table`** (`bool_bodies.rs`) is where a person would lean something: splayed legs. But its subject is legs whose outer faces are flush with the top's sides, glued on a decided zero (Ev, PR #71), and a splayed leg has no such face. It is also five kernel boxes built at the K-probe's scalar too, and not a document, so this row's door is not there.
- **`clevis`**: the ears and hubs carry one straight pin through both, so nothing in it leans.
- **`s_duct`**: a duct can step aside as one leaning run, but the scene is the swept S.
- **`duct_adapter`**: an offset is a slide of the loft's stations. An extrude has no part in it.
- **`bearingplate`, `projectbox`, `crosslap`, `bossplate`, `twopeg`, `silhouette`, `az`**: kernel bodies, each made of plates, pegs and prisms that are square to something they meet.

- **`lily`** has the one leaning extrude that the tour asks for. Its wall 3 (`lily::wall_probes`, "tilt a leaf out of its own plane the cheap way") calls the kernel's `extrude` along `(0, 0.3, 0.04)` and is pinned on `ExtrudeError::ObliqueExtrusion`, because a leaf's outline is two arcs. It waits on `work/lathe/an-extrusion-along-a-tilted-direction-refuses.md` (PR 10812). When it builds, a leaf could lean; the lily is no document, so it would not use `Node::Extrude`'s slide.

Of the scenes that other lanes held, or that are plainly no place for it, read by their module docs alone:

- **`heatsink`**: its fins are drafted, which is the lean that a fin has. A raked fin would be a second one.
- **`impeller`**: the blades are extruded along the axis that they turn about, and a lean in one direction is not a blade's twist.
- **`soapdish`**: pegs and slots, square to the tray. The pegs are round, which waits on PR 10812 too.
- **`bracket`, `plate`, `checks`, `chain`**: plates, bars and pins, each square to its own bores or its neighbour.
- **`diefillet`, `diechamfer`, `die`**: cubes.
- **`rocker`, `spacer`**: a plate whose outline is the subject, and a block.
- **`curvedcut`**: the letters are engraved straight down, and what is tilted is the cut.
- **`cutaway`, `voidbox`**: the project box again, and boxes.
- **`ring`, `teapot`, `torusvessel`, `fivewall`, `snowman`, `bud`, `vase`, `sheave`, `chute`, `klein`, `tube`, `tubewall`, `lofts`, `twisted_duct`, `twisted_tube`**: revolved, lofted, swept or bent, with no extrude that carries the shape.

## What to do with it

The bench (`assembly.rs`) has posts that could splay, once PR 11609 has landed, but splaying them only for the feature would be the same bend. So a small stool with splayed legs, a stop of its own, is the likelier home. Whoever takes this row decides that against what a new stop costs (`work/demos/plan.md`, "How a unit works").

## Closed 2027-01-02

`demos/tour/src/stool.rs` is that stool, with round legs: each is a disc
extruded by `slide: [leg_height * tan(splay), 0]`, drilled, and rung about
the seat's axis. It is an assembly of a seat and legs that touch, and not
one body, so no leaning wall is united with anything.
