---
id: no-scene-extrudes-at-a-lean
kind: unit
title: No scene extrudes along a leaning direction (Node::Extrude's slide)
status: open
opened: 2026-12-26
priority: P2
cost: E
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

What would lean, in scenes that were held: the posts of the bench (`assembly.rs`), or the fins of the heat sink, which are drafted already. A splay-legged stool as a stop of its own is the plainest.
