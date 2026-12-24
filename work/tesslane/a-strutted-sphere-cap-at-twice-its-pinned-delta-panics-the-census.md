---
id: a-strutted-sphere-cap-at-twice-its-pinned-delta-panics-the-census
kind: issue
title: The strutted sphere cap refuses Triangulation at δ 0.01 and 0.1 but panics the chord census at δ 0.2
status: closed
opened: 2026-12-05
closed: 2026-12-24
priority: P3
cost: M
---


Found by the rectangle-lane measurement's shadow run, which meshes each body at δ, 2δ and δ/2 (branch `tesslane/rectangle-measure`, base `dfa1b3c780`). This is a curved-lane case and needs no switch.

`mesh/tests/loops_the_meridian_guard_admits.rs`, `a_strutted_cap_outside_the_contract_and_the_valid_seamed_cap_answer_as_pinned`, pins `cap_with_a_spur(FRAC_PI_2 - 0.3)` as "refused: Triangulation" at δ 0.01 and 0.1. The body is tier-1 valid, and tier 2 refuses it. At δ 0.2 the same body, still routed to the curved lane, does not refuse. It panics in the debug chord census (`mesh/src/tessellate.rs`, `unpaired_chord_segment`): "chord segment Some((0, 2)) is an edge of 1 face triangles". The chart lane panics the same way at that δ. The census is the raising site and carries counts only. The cause is not measured.

The body is outside the closed-body contract, so this is low priority. But a typed refusal at two δ next to a panic at the third is the shape fail-loud is meant to rule out.

## Closed (2026-12-24, tracker clean-up): moot

Tier 2 refuses the strutted cap, and `mesh::tessellate` takes only finished bodies (PR 9054), so it cannot be meshed. Its fixture is gone from `crates/mesh/tests/loops_the_meridian_guard_admits.rs`, which keeps only the valid cap.
