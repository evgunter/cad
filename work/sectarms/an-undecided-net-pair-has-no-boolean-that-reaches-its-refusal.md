---
id: an-undecided-net-pair-has-no-boolean-that-reaches-its-refusal
kind: issue
title: No boolean reaches the refusal of two neighbours on undecided nets, so it has no end-to-end row
status: open
opened: 2026-12-24
---

The merge and tier 3 refuse two neighbouring faces on splines that nothing
decides one surface or two (`merge_faces::pair_continues`,
`ContinuationUnread::Nets`). The row
`boolean::refusal_routes::tests::neighbours_on_undecided_nets_refuse` asks
`merge_coplanar_faces`, tier 3's check 12 and `gate_maximal_faces` on a body
built by hand. No row goes through `union`, `subtract` or `intersect`.

**Why none does yet.** An operand cannot hold such a pair, since tier 3
refuses it. So a boolean has to bring the two walls together, and their nets
have to reach over each other. Both walls are then cut from wider ones, and
the cut edge bounds a face whose neighbour lies on almost the same surface.

**The poses tried**, on 24da5a25a with the refusal added: two square lofts of three sections, cut
where they share a line of the front wall, the second one's wall turned about
that line, then united both ways.

- Flat walls over `x` in `[−1, 3]`, kept on `[0, 1]` and `[1, 2]`, hinged on
  `x = 1`. The far ends of the wide wall stand `2s` off, `s` being 0, 0.25ε
  and 0.1: the union refuses `SplineCrossingUnsettled` both ways. At 2.5ε and
  7ε the cut itself refuses (`Escalated`, `EntersRead::Enters`).
- Walls bowed in `z` by 0.25, kept below and above `z = 1`, hinged there. At a
  slope of 0, 0.25ε, 12ε and 0.1 the union refuses `SplineCrossingUnsettled`
  both ways. At 5ε the cut refuses as above.

**What it waits for:** the crossing stage's reading of an edge that bounds a
glued face, on the branch `sectarms/a-fitted-edge-lies-on-its-glued-face`
(PR 10440). That settles the poses whose walls are glued. In band the walls
are not glued, so the crossing may refuse there still, by its own margin.
Then the row to write is that the union refuses typed whichever stage meets
the pair first, and builds on either side of the band.
