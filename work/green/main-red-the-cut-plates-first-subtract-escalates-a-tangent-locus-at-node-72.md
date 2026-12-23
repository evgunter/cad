---
id: main-red-the-cut-plates-first-subtract-escalates-a-tangent-locus-at-node-72
kind: issue
title: main red (nightly tour): tolerance::the_cut_plates_first_subtract_refuses_a_bores_u_ref_over_the_study escalates Coincidence(TangentLocus, Moot) at node 72, with no open row
status: closed
opened: 2026-11-26
priority: P1
closed: 2026-12-03
pr: 8085
---


Filed by the LATHE orchestrator. LATHE's one-band lane measured this, running each red row alone while landing PR 7414.

- **The row:** `demos/tour/tests/tolerance.rs`, `the_cut_plates_first_subtract_refuses_a_bores_u_ref_over_the_study`, a nightly tour row (`--cargo-profile ci-tour`).
- **On main `5e04ac6561`:** red. The first Subtract escalates `Escalated{Coincidence(TangentLocus, Moot)}` at node 72 (`cc_parallel`), where the row expects its refusal.
- **On LATHE's merged head:** red the same way.
- **On LATHE's stack before the main merge (`a8a9d3a9b6`):** green.

No open row names it. `work/vigil/a-slow-row-added-to-a-demo-suite-runs-nowhere-on-the-pr-that-adds-it.md` explains why no PR saw it: demo slow rows run only nightly. The file's recent changes are the directed-segment fix passes (29d77acbb8, 5a19addabc, 2026-11-23).

## Closed

The test this row names is not on main. `the_cut_plates_first_subtract_refuses_a_bores_u_ref_over_the_study`
was a LATHE-stack name. Main's row for the same cut plate is
`tolerance::tests::the_cut_plate_evaluates_over_its_study_box_with_no_node_refusing`
(`demos/tour/tests/tolerance.rs`, written by `f88e5f24ed`; `8959a65ccf`
took the old name out of `demos/tour/.config/nextest.toml`). It passes
in the nightly's tour suite (k-lint release-default job) on 11-30, 12-01
and 12-02. No hold (PR 8085, GREEN U27).
