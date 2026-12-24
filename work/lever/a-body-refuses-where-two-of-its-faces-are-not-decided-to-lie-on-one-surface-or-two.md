---
id: a-body-refuses-where-two-of-its-faces-are-not-decided-to-lie-on-one-surface-or-two
kind: issue
title: A finished body refuses where the kernel cannot decide whether two neighbouring faces lie on one surface or on two, so an ordinary cone of flat facets refuses
status: open
opened: 2026-12-24
priority: P1
cost: H
design: true
---

**What happens.** Tier 3's check 12 (`mergeable_at_rest_errors`,
`crates/topo/src/validate.rs`) asks of every two faces that share an edge
whether a merge would make them one. Where the face-pair door
(`topo::boolean::carrier_pair`) decides neither one surface nor two, the
body refuses `MergeUndecidedAtRest`. The merge that ends a STEP import
refuses the same pair (`Merge { Escalated { NeighbourCoincidence } }`).

Neighbouring flat facets of a round shape reach it. Found by the review of
PR 10807, through the public STEP import at ε = 1e-6; `far corner` is how
far a facet's farthest corner stands off its neighbour's plane:

| body, all faces planar | far corner | main (`06416d11d6`) | PR 7948's branch with main merged |
|---|---|---|---|
| cone, radius 2 mm, height 5 mm, 100 facets | 7.3ε | imports | refuses |
| cone, radius 10 mm, height 30 mm, 240 facets | 6.5ε | imports | refuses |
| cone, radius 1 mm, height 5 mm, 64 facets | 9.4ε | imports | refuses |
| countersink, radius 3 to 2 mm over 1 mm, 100 facets | 8.4ε | imports | refuses |
| countersink, radius 4 to 2.6 mm over 1 mm, 100 facets | 9.2ε | imports | refuses |

At ε = 1e-9 these sizes import on both; the same shapes scaled to ε refuse.
The far corner is about `r · (2π/n)² · cos(slope)`, and the gap is wherever
that lies between ε and Kε.

**Why the branch differs.** Main parts two carriers by the tilt between
them times the farthest distance in the faces, which is no distance of any
point (PR 7948). The branch asks for a known point of one face that stands
past the band off the other's surface. No point of these facets does.

**Also met by** a tetrahedron needle 2.6ε wide
(`a_hair_is_not_held_within_a_multiple_of_its_area`, `topo/props.rs`).

**It holds PR 7948 back from main**: Ev's standing word is that a class of
valid bodies which newly refuses comes to Ev where someone is likely to
write one (PR 8299).

Probes: `lever/main-merge-review` (`574820fcf5`),
`crates/step-import/tests/a_faceted_cone_imports.rs`.
