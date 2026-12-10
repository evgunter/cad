---
id: main-red-a-near-square-rod-minus-a-box-refuses-at-the-default-eps
kind: issue
title: Main red: near_circular_sections' near-square rod minus a box, as built and turned, refuses its subtract at the default ε with a margin inside the ambiguity band
status: closed
opened: 2026-12-09
priority: P0
cost: M
closed: 2026-12-09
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

## Closed (2026-12-09)

Pinned, and the fix filed on SPLICE at P0:
`work/splice/a-near-square-rod-minus-a-box-refuses-its-departure-in-band-since-8579.md`.

- **What main reads:** both rows refuse their subtract at the first site
  they try, `Escalated { Coincidence(SectorSide, Moot) }` on
  `curve_face_departure`, at every ε row, not the default alone: as built
  at r 1e-2 (margin -4.897e-9 / -4.820e-6 / -4.897e-12), turned at r 1
  (-7.345e-9 / -7.343e-6 / -7.345e-12), each inside its band.
- **Causing merge:** PR 8579 (`splice/germ-plane-since-7920`, merge
  `34ebbacc2e`), which reads a bound's side at a shared vertex by its
  departure. Hosted probes on its first parent (run 48470735080, both
  build) and on the merge (run 48470745630, both refuse); nightly
  12-06 passes both, 12-07 fails both.
- **Why a miss:** the rod's wall crosses the box face at a right angle;
  the departure read is second order by construction, a tilt of 4 mrad
  refuses at ε 1e-6. This is not the gray zone
  `a-sphere-section-edge-within-the-band-of-its-partner-refuses-its-departure`
  closed as honest, where the edge lies within the band over its span.
- **The pin:** both rows run under `test_utils::pinned_red::row` at
  1e-9, 1e-6 and 1e-12, on the site and the in-band reading
  (`common::escalation::in_band_on`: margin and band), so they go red
  when the subtract builds or stops elsewhere.
