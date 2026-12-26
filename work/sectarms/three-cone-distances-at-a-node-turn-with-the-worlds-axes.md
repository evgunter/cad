---
id: three-cone-distances-at-a-node-turn-with-the-worlds-axes
kind: issue
title: Three distances beside a cone's apex are norms of a box on the world's axes
status: open
opened: 2026-12-23
priority: P3
cost: E
---

PR 9826 reads a wall against a curved partner in a frame that the pair
fixes, so that turning both changes nothing. Three distances beside a
cone's apex are still norms of a box on the world's axes:

- `off_apex`, on the node's box (`crates/geom-brep/src/pair_section/spline_implicit/sweep/critical.rs`);
- `apex_alone`'s cube (`crates/geom-brep/src/ssi/enclose.rs`);
- the chord against an end (`crates/geom-brep/src/ssi/one_arc.rs`).

They are sound: a box holds its set on any axes. Their widths turn with the
axes, so near a threshold a turned pair could refuse where the upright one
certifies. No case is known: 360 rims on cones certify alike in four storings
at ε 1e-6 (209 each). Read from the code by 9826's reviewer.

**Owed:** a pose that shows it, or the three read in the pair's frame.
