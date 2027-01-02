---
id: one-stored-point-is-never-true-at-a-dual
kind: issue
title: One stored point is never true at a dual, so a seeded build reads no collapsed side and no pinned skin row
status: open
opened: 2026-12-26
priority: P2
cost: E
---

Found by the sweep of `a-duals-plain-constant-reads-every-slot-and-its-readers-select-by-tangent`. Read, and not run.

`bit_identity::one_stored_point` (`crates/geom-core/src/bit_identity.rs`) reads `eq_bits`, which answers `None` at a scalar with no bit channel, and a dual has none. So it is `false` at every dual, whatever the points. Its readers select by it:

- `chart_singularity::one_stored_row` and `spline_collapsed_row` (`crates/geom-brep/src/chart_singularity.rs`): a net's collapsed side is not seen;
- `sweep::skin`'s `chord_length_parameters` and `skin_with` (`crates/sweep/src/skin.rs`): a pinned corner's row is solved where the plain build passes it through;
- `NurbsSurface`'s collapsed-pair blend and its collapsed-row test (`crates/geom/src/surfaces/nurbs.rs`).

DL5.3 (geom-core README) takes a selection on the value alone, so a dual should answer as its value part does. A row that is one point in value may hold points that move apart, and the branch taken has to carry that: the skin's pinned row takes the first section's point for every section. The selection is by the scalar's type and not by the tangent, so every seeded build parts from the plain one, and slots do not part from each other.

`a-spline-walls-collapsed-side-is-not-read-at-a-dual` (SPLINEWALL) is the first bullet's loss met from a loft, and its fix is the channel that this row asks for. `plain_constant`'s answering for a dual's value does not reach `eq_bits`, so it changes nothing here.
