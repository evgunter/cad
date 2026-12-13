---
id: the-centre-is-a-datum-with-a-closed-list-of-callers
kind: unit
title: the centre is a datum: the Centre type, its two gated doors, and its closed list of callers (reporters and datum mints)
status: dispatched
opened: 2026-12-13
priority: P1
cost: M
branch: conic/centre
refs: [a-circles-centre-is-read-as-a-datum-under-the-conic-gate, 7523]
---


Split by the CONIC orchestrator on 2026-12-13 from `a-circles-centre-is-read-as-a-datum-under-the-conic-gate` (P2, parked on the four-mints unit), under `work/README.md` Priority ("split it, when only part of the fix does"): the P1 lanes in flight each meet reads that are on `Centre`'s closed caller list (a reporter into a centre-form format, or a mint of a new entity's datum) and would otherwise leave them pinned. The `Centre` type is decided (Ev, PR 7523): a wrapped value that cannot be added to a vector, stored on a centre-held conic and derived on an arc-held one, never panicking, with two gated doors (`axis_line()` and one coordinate door) and a closed caller list. This unit builds it and moves the list's members onto it; the parent keeps the circles' datum reads that decide nothing yet and wait on whether an arc-held circle is minted.

Known members (from `conic/poly-topo`'s survey): topo `readback.rs` `edge_pose`, `splitting/section.rs` `plane_section`, `boolean/join.rs` `germ_section_loops` and `pk_section`, `injective.rs`'s sphere centred on a circle's axis, `ring_path.rs` `path_parity`'s meridian-crest plane; and `step-export` `writer.rs` `edge_curve`.

Settles when `Centre` exists with its gate, every read on its closed list goes through it, and no deciding read does.
