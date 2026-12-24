---
id: a-half-revolves-end-roles-name-nothing-once-its-caps-are-one
kind: issue
title: A half revolve's end-cap, end-meridian, axis-edge and pole roles name nothing once its caps are merged into one
status: open
opened: 2026-11-30
priority: P3
cost: E
design: true
refs: [half-revolve-caps-are-never-an-operand]
---



Filed by STRUT's U2 lane (tier 3 checks maximal faces, Ev's ruling 1 on PR 7891).

## What

`Revolution::Partial(π)` of an axis-touching profile now ends with the merge that makes its two caps one face (`sweep/src/revolve/partial.rs`, `one_cap`). Its key bundle reads every key through the merge's lineage (`sweep::RevolvedKind::Partial`): `start_cap == end_cap`, an on-axis run's meridian is `None` (the axis edge is inside the one cap), a meridian the closing join made one with its twin across a pole names the joined edge in both chains, and that pole is `None`.

The naming lane (`editor-core/src/names/emit_sweep.rs`, the `Partial` arm) now names each live entity once, by its start role: `RevolveCap(Start, region)` for the one cap, `Meridian(Start, run)` for a joined meridian, nothing for a merged axis edge or a joined-away pole. So on a half turn these names bind nothing: `RevolveCap(End, region)`, `Meridian(End, run)` of a run whose meridian was joined across a pole, `AxisEdge(run)`, and `Pole(v)` where the join took the pole.

## Why it is a question

A reference authored against a quarter turn's end cap, re-run at θ = π, now reads its target as gone rather than as the one cap. Whether a role that the merge folded into another entity should resolve to that entity (an alias), report itself merged, or stay unbound is the naming lane's call. Nothing in the suite authors such a reference today.
