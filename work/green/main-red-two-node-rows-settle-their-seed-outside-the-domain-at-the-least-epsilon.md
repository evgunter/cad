---
id: main-red-two-node-rows-settle-their-seed-outside-the-domain-at-the-least-epsilon
kind: issue
title: main red (slow set, least ε): two node rows refuse a seed settled 1e-14 m outside the march's domain
status: closed
opened: 2026-12-27
priority: P1
cost: M
closed: 2026-12-29
---

Two `geom-brep` rows fail at ε 1.37e-12 and pass at 1e-9 and 1e-6, both in
`crates/geom-brep/src/pair_section/spline_implicit/node_rows.rs`:

- `a_nearly_osculating_pair_certifies_however_its_partners_frame_is_stored`, at
  "the torus turned 0"
- `a_node_pair_carries_however_it_is_turned`

Each reads `Unaccounted`, by the march:

> Newton refinement settled a realized (third-order Frenet approximant) seed onto
> the surface pair 1.0e-14 m outside the march domain

They fail so on main `c1b0de8e9ad` with the march's settle as it was before PR
11815 (1.0e-14 and 2.0e-14 m) and with that PR's. With that PR the second stops at
a turn of 2.1 and not of 0.3.

A seed 1e-14 m outside is far inside ε, so the refusal reads a rounding and not a
place. Not looked for: which merge turned it, and whether the seed's door should
read the band.

## Closed (2026-12-29, GREEN lane A): one settled, one pinned on ONEROUND

- `a_nearly_osculating_pair_certifies_however_its_partners_frame_is_stored` passes
  on main `7b1271a29d6` at the default ε, 1e-6 and 1.37e-12. Its turn came back
  between this row's main `c1b0de8e9ad` and today's; which merge did it was not
  looked for.
- `a_node_pair_carries_however_it_is_turned` still refuses at 1.37e-12, now at the
  sphere turned 0.3, a seed settled 1.0e-14 m outside the march's domain. It turned
  red at ONEROUND's PR 11605 (`33a3f5633c1`; green at `4aa4b173b6d` before it),
  bisected locally. Pinned at the least ε on `work/oneround/a-node-pair-turned-refuses-at-the-default-eps-since-pr-11815-and-at-the-least-since-pr-11605.md`, which also holds its default-ε
  red.
