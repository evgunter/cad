---
id: check-4-refuses-an-edge-between-two-tops-that-part-by-little-more-than-the-band
kind: issue
title: Check 4 refuses a legal cut whose floor turns against a top leaning 0.3 eps per unit over 50, since the wedge between the two reads in the band
status: closed
opened: 2026-12-26
closed: 2027-01-02
priority: P2
cost: M
refs: [a-join-of-two-edges-on-two-near-parallel-planes-takes-back-a-real-corner]
---

Found by the review of PR 11488 and run again by its lane, 2026-12-26, at eps 1e-6 and 1e-9 and in three frames, all alike.

**The body.** A slab from z = -1 to a top leaning 0.3 eps per unit of x, x from -50, united with a wall to x = 3 and z = 1, less the wall's part over z = 0. The planes of the top and the floor cross at x = 0, and the outline between the two faces turns beside that line.

| The outline between them | The cut |
|---|---|
| (0.4, 0), (-0.4, 0.5), (0.4, 1) | `SliverDihedral`, `Sign` in the band |
| (0.2, 0), (0.6, 0.3), (0.1, 0.6), (0.3, 1) | the same |
| (0.3, 0), (-0.3, 0.3), (0.3, 0.6), (-0.3, 1) | the same |
| (0.3, 0), (0.4, 0.4), (-0.4, 0.5), (-0.3, 1) | the same, and with a slab of 200 |
| (0.3, 0), (0, 0.5), (0.3, 1) | builds, right |

With a slab of 200 the first three build, at eps 1e-6 and 1e-9. With one of 100, the first refuses as well where its turns are at 0.8 and -0.8. Before PR 11488 all four built, but wrong: the join had taken their corners away, so check 4 never saw these edges.

**Why it matters.** DESIGN `[topology.tiers]` makes an edge legal where its two faces part, and these part by 15 eps at the slab's far end. `crates/topo/README.md`, "How the wedge at an edge is read", marks as *Not yet* that check 4 asks every edge for its class. 

P2: a refusal, and only where two faces part by little more than the band over their whole length.

## Mended

**Most likely by PR 10868**, which makes an edge legal where its faces part and merged on 2026-12-29. Run again on 2027-01-02 on the merge of main into PR 11488, in three frames, with slabs of 50 and 200, at eps 1e-6 and 1e-9: every cut in the table builds, with every corner. Pinned by `one_line_of_two_shallow_planes_is_one_edge::corners_on_either_side_of_the_planes_own_line_stay` (topo).
