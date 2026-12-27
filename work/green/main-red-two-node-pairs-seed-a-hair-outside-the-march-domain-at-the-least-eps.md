---
id: main-red-two-node-pairs-seed-a-hair-outside-the-march-domain-at-the-least-eps
kind: issue
title: main red at 1.37e-12: two node pairs refuse, a march's seed settled a rounding outside its domain
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Two slow-set rows of `geom-brep` fail at the least admitted ε on main at
`a27ecf24c0`, each run alone. At 1e-9 and 1e-6 they pass, on a branch merged with it
(`crates/geom-brep/src/pair_section/spline_implicit/node_rows.rs`):

| row | what refuses |
|---|---|
| `a_node_pair_carries_however_it_is_turned` (`:1370`) | the sphere turned 0.3 about `z`: a seed `1.0014e-14 m` outside the march domain |
| `a_nearly_osculating_pair_certifies_however_its_partners_frame_is_stored` (`:1272`) | the torus turned 0: a seed `1.9952e-14 m` outside it |

Both answer `Unaccounted`, "Newton refinement settled a realized
(third-order Frenet approximant) seed onto the surface pair … outside the
march domain". The seeds are off by a rounding of the domain's own ends, a
hundredth of ε. Which merge turned them red was not looked for.
