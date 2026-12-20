---
id: a-seam-split-at-a-grazing-tilt-refuses-departure-on-the-ellipses-rounding
kind: issue
title: A seam split at a grazing tilt refuses Uncertified Departure at its vertex on the ellipse's rounding alone
status: open
opened: 2026-12-17
priority: P2
cost: E
---

## Finding

CI's `test (kernel)` job on PR 9553 (run 50141295039, job 154615775132, head `dd8728c2c3`, default ε, `--profile ci`) reds
`sweep::all an_aimed_ray_from_far_reads_a_split_side_right::a_seam_split_at_a_grazing_tilt_refuses_its_vertex_as_the_kernels_limit`
(`crates/sweep/tests/an_aimed_ray_from_far_reads_a_split_side_right.rs:163`).
At `φ −0.9434782608695653`, `ψ 5e-1`, `L 0`, sign 1, "a side refuses on the
ellipse's own rounding alone": `EmbeddingUncertified { Uncertified { a: 2v1,
b: 8v1, shared: Vertex(1v1), arm: Departure } }`.

`work/conic/a-section-end-pin-reads-its-miss-along-a-grazing-ruling.md`
uses this test as a witness at `ψ 1e-7`, ε 1e-9, for a section-end pin. It
does not hold this refusal at `ψ 5e-1`.

The refusal kinds involved (`EmbeddingUncertified`, `SelfContactUnread`, `BoundaryMeetsItself`) exist only on the gate: none appears in `crates/` on main `2bc8597ba0`, the gate's last main merge. So the gate's at-rest gate brought it. Which gate merge first turned it red has not been traced.

## Fix

Read whether the vertex `1v1` between `2v1` and `8v1` is the
departure-corner shape an open EMBEDCORNER row owns. If so, attach the
test there. If not, this row stands.
