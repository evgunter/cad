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

**A cylinder too, where the edge crosses it at a shallow angle.** A block with
a round groove (`r` 1 m) 2.74e-10 m deep aslant one edge, shelled by half the
groove's half-width at ε 1.37e-12, refuses `VertexDisagreement` on a gap of
2.5e-11 m. The edge meets that groove's wall at a slope near 1.7e-5, so a
rounding of the wall's place moves the crossing 1e5 times as far along the
edge. Run only with the rule that looks past the groove's middle for a corner
(`own_crossing`), not on main before it. `sweep`'s
`a_shallow_groove_shells_however_far_its_corners_slide` keeps its groove at
least 2e-7 m deep for this.
