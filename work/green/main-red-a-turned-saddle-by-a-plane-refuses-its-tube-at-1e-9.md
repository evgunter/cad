---
id: main-red-a-turned-saddle-by-a-plane-refuses-its-tube-at-1e-9
kind: issue
title: main red at 1e-9: a saddle and a plane turned together refuse their section, the tube's transversality undecided
status: open
opened: 2026-12-27
priority: P2
cost: M
---

`geom-brep`'s slow row
`pair_section::spline_implicit::node_rows::a_node_pair_carries_however_it_is_turned`
(`crates/geom-brep/src/pair_section/spline_implicit/node_rows.rs:1370`), run
alone at the default ε:

`the plane turned 0.7 about Vec3 { x: 1.0, y: 2.0, z: 3.0 } is read:
Pinched { predicate: "geom_brep::SectionLimbRead::TubeTransversality" }`

| main at | |
|---|---|
| `d1e9289c4c` | green |
| `5fc09e2546` (PR 11786) | green |
| `9a2ec50549` | red |

So a merge after PR 11786 turned it red. Those that touch the sections or
their searches are PRs 10843, 11690, 11789, 11815 and 11577; which of them it
is was not looked for.

The row is red at the least ε for another reason, a seed outside the march's
domain (main's `main-red-two-node-rows-settle-their-seed-outside-the-domain-at-the-least-epsilon`).
