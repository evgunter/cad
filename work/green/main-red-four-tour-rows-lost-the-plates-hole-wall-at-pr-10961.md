---
id: main-red-four-tour-rows-lost-the-plates-hole-wall-at-pr-10961
kind: issue
title: Main red: four tour rows lose the cut plate's first hole wall by name since PERF PR 10961
status: closed
closed: 2026-12-26
pr: 11304
opened: 2026-12-26
priority: P1
cost: E
---


Found by the GREEN orchestrator on PR 11270's `demos (tour + wild)` job (160349431477, main
`f9cadce33b7`). Four `demo-tour` rows panic at `demos/tour/src/plate.rs:322`, "each hole has a
cylindrical wall":

- `gallery::tests::the_cut_plate_is_its_product`
- `lanes_at_the_nominal::tests::the_tours_driven_witnesses_record_alike_at_the_nominal`
- `tolerance::tests::the_plate_verdicts_hold_their_bits`
- `eps_regression::certified_cells_run_green_at_default_eps` (the `demo-tour certified` run)

They pass on the hosted job of run 51842295443 (main `95f766ba560`).

## Cause

**PERF PR 10961** (merge `5cced93e659`, a cut passes on the names of the body it cuts; names
README N1, as Ev decided on #10510). First-parent bisect of `the_cut_plate_is_its_product` over
main from `95f766ba560`: green at the merge's first parent `eae56d2bf8a`, red at the merge. The
plate picks each hole's wall by name, and spelled the first hole's wall through both cuts (the
second cut's `From` around the first's). The second cut now keeps that face's name, so the
spelling names nothing. PR 10961 ran neither the tour's tests nor `demos/wild`.

## Closed (GREEN, lane C, PR 11304)

A deliberate move, re-spelled with its reason: the first hole's wall is named through the cut that
made it, `from(face().node(minted_a))`, as the second's already was. On the branch the four rows
pass (certified_cells in 904 s, local), the plate verdicts with their pinned bits unmoved.

Main landed the same re-spelling first, in ATTEMPTS PR 11309 (commit `6ede27122f3`, merge
`f712fcddd85`), so PR 11304 takes main's `plate.rs`.
