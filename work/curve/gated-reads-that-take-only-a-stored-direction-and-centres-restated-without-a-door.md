---
id: gated-reads-that-take-only-a-stored-direction-and-centres-restated-without-a-door
kind: issue
title: Two gated conic reads take only a stored direction, and a centre restated without a gated door is unswept
status: open
opened: 2026-12-13
priority: P3
cost: C
refs: [7523]
---

Found by `conic/centre` (PR 9143) and disclosed there unscheduled.

- **Two gated reads that take only a stored direction.** `crates/topo/src/splitting/section_loops.rs` `whole_conic_principal` reads `conic.frame()` for its `u_ref` alone, and `crates/topo/src/offset_axial.rs` `mint_carrier`'s `normal_of` reads `c.frame()` for its axis alone. Neither reads the centre: each is `Conic::u_ref` / `Conic::axis`, stored and derived from nothing, and its pin in `scripts/gates/conic-centre-reads.counts` falls by one with it. Left to the lanes editing those files (`conic/poly-topo`, `conic/maps`).
- **The sweep's blind spot.** `conic/centre` placed the 196 production reads clippy reports at the gated doors. A centre restated without a gated door is not among them: `Curve3::data()` walking the stored point by name, `point_at(θ) + second_derivative_at(θ)`, a full turn's cover ball (`cover_over(full turn).ball().0`), and a centre restated from another (`lp.axis.origin + (lp.axis.origin − p)` in `crates/topo/src/boolean/join.rs` `bool_connect`). `scripts/gates/conic-centre-reads.sh` lists those shapes as what its census cannot see. Nobody has swept for them, and any one that decides is a centre read the gate does not count.

Settles when the two reads ask the conic for its direction, and a sweep shaped at those restatements has placed each one it finds.

