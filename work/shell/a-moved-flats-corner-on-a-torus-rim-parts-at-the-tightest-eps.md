---
id: a-moved-flats-corner-on-a-torus-rim-parts-at-the-tightest-eps
kind: issue
title: A flat moved on a round-rimmed disc refuses at the tightest ε, its corner's two feet a few 1e-11 m apart
status: open
opened: 2026-12-24
priority: P2
cost: M
---


A disc with a half-round rim (`R` 0.05 m, rim 0.005 m), cut by a flat 0.036 m
off its axis, and the flat moved by `topo::replace_faces_offset`. At ε 1e-6
and 1e-9 all three moves of `sweep`'s
`a_flat_on_a_round_rimmed_disc_moves` build. At ε 1e-12 none does: moves of
-5e-4 and 5e-5 m escalate `ReplaceFaceRead::VertexAgreement` (margin
-9.8e-12 m for the first), and one of 5e-4 m refuses `VertexDisagreement` on a
gap of 2.5e-11 m. The first is the same on main at `a583df494c`, the merge base of PR
10502, so it is not that PR's.

At ε 1.37e-12, the least the tests run at now, the first escalates as above and
the second escalates at certification (`CertifyRead::EndpointStart`).

So the corner found on the moved flat and the end of an edge's section miss
each other by tens of picometres on a body of centimetres, which is thousands
of roundings and more than the tightest band.

*Not known*: which of the two feet is off, and whether it is the plane × torus
oval's or the rim circle's. The row stands down there, by name.
