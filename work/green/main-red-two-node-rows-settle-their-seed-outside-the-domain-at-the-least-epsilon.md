---
id: main-red-two-node-rows-settle-their-seed-outside-the-domain-at-the-least-epsilon
kind: issue
title: main red (slow set, least ε): two node rows refuse a seed settled 1e-14 m outside the march's domain
status: open
opened: 2026-12-27
priority: P1
cost: M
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
