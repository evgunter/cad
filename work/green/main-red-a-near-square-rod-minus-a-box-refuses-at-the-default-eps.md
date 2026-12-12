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

Pinned. The fix is filed on SPLICE at P2:
`work/splice/a-near-square-rod-minus-a-box-refuses-its-departure-in-band-since-8579.md`.

- **What main reads.** In each row, the sites with
  `r·sin θ = 4·escalate` and `6·escalate` refuse their subtract
  `Escalated { Coincidence(SectorSide, Moot) }` on
  `curve_face_departure`, inside the band. This holds at every scale
  and every ε row. Every other site builds at its closed-form volume.
  - The tilts are a stress pose scaled to the band. The refusing window
    is about `8ε < r·sin θ < 82ε`.
  - This band is the orchestrator's ruling, and it re-bands to P0 if a
    short divider arm is measured to bring the window to ordinary tilts.
- **Causing merge: PR 8579** (`splice/germ-plane-since-7920`, merge
  `34ebbacc2e`).
  - Hosted probes at default ε, on the merge's first parent (run
    48470735080, both rows build) and on the merge itself (run
    48470745630, both refuse).
  - The 12-06 nightly passes both rows at every ε row; 12-07's fails
    them.
- **Mechanism.** `sectors::section_span` cuts the divider's section
  span at 0.5 rad, and `carrier_distance::departure` reads its far end
  at `0.1224·r·sin θ`. That reading is a synthetic span tangent to the
  box face by construction, not a real edge in the band.
- **The pin.** Each row reads every site, then stops on the list of
  sites refusing in band. `test_utils::pinned_red::row` pins that list
  at 1e-9, 1e-6 and 1e-12: the count, each site, and its margin and
  band.
- **Filed alongside:** `work/green/per-eps-pin-text-has-three-spellings.md` (P4).
