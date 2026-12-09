---
id: main-red-a-near-square-rod-minus-a-box-refuses-at-the-default-eps
kind: issue
title: Main red: near_circular_sections' near-square rod minus a box, as built and turned, refuses its subtract at the default ε with a margin inside the ambiguity band
status: open
opened: 2026-12-09
priority: P0
cost: M
---

## Finding

Found by EMBEDCONE's lane `embedcone/cut-remeasure` (2026-12-09) off its
own rows, and confirmed on main by hosted `probe.yml` run 48255727557
(`--ref main`): two slow-set tests in `crates/sweep/tests/near_circular_sections.rs`
fail at the default ε,

- `near_circular_sections::a_near_square_rod_minus_a_box_builds`
- `near_circular_sections::a_turned_near_square_rod_minus_a_box_builds`

The subtract refuses with a margin inside the ambiguity band. Neither is
`work/green/nightly-reds-the-1e-12-rows.md`'s case (that row lists the
turned one at ε 1e-12, `VolumeUncomputable`). Not traced: which merge turned
them red, and whether the refusal is the boolean's or the certificate's.
Filed here as a main red for GREEN to assign. (EMBEDCONE orchestrator)
