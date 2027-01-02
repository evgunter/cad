---
id: the-volume-beside-a-traced-edge-widens-faster-than-eps
kind: issue
title: The volume of a part with a traced edge on a torus is read 0.02 to 0.03 wide at an epsilon of 1e-6
status: open
opened: 2027-01-02
---


A plane tilted 3° across a torus (radii 0.6 and 0.15) cuts it in traced
edges. The bracket that `topo::mass_properties` gives for a 4 × 3 × 2 block
with that groove, at `f64` and the pinned resolution:

| ε | wall drafted after the groove | groove cut after the draft |
|---|---|---|
| 1e-9 | 1.4e-7 | 8.6e-8 |
| 1e-7 | 5.8e-4 | 3.6e-4 |
| 1e-6 | 3.5e-2 | 1.9e-2 |

Each holds the closed form, 23.866760340585294, so none is wrong. The width
grows some 50 times for the last factor of 10 in ε, and is 3.5e-2 of a groove
whose own volume is 0.13. The boolean's part shows it alike, so it is the
reading of the face or its edges and not how the edges were made.

It was at most 1e-4 at 1e-6 on the branch of PR 11527 before it merged main at
7be8f2974de (2027-01-02), from 7039f66ba5e, so a change between the two brought
it. Which one was not looked for. The row that shows it is
`draft_curved_neighbours::a_ring_shaped_groove_matches_its_closed_form`, which
holds the draft's bracket to the cut's.
