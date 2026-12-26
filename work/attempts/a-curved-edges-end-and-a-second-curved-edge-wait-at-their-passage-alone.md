---
id: a-curved-edges-end-and-a-second-curved-edge-wait-at-their-passage-alone
kind: issue
title: A curved edge's end, and a curved edge read again beside a met one, are marked at their passage alone, so a box could pass over what a member stands them for
status: open
opened: 2026-12-26
priority: P2
---

From the review of PR 11280 (its N2 and N3), by inspection. No wrong reading is known.

PR 11280 cured this for the line edges of planar faces: an end that a member may
be shown inside waits as near as its two faces' crossings, since a member inside
it stands the edge for them. Two marks in `topo`'s
`solid_contain/curved_edges.rs` have no such bound:

- **`narrow`** reads a face met at one edge again at its other edges, and marks a
  curved one where the ray passes it. The met edge's span does not include that
  passage. 18,000 boxes at curved needles, by the reviewer: 9 answered with
  nothing open, and no member beside them parted.
- **A curved edge's end** (`Passes::End`) is marked at its passage alone. It is
  shielded today only because `geom_brep::curve_pair::Span::read` leaves its
  escalation on the box, so the box is not clean. A change that takes that
  reading off the record brings PR 10525's defect back at curved ends.

**Done** when both wait at the near bound of what a member would stand the edge
for, with a draw at a curved thin corner, or when it is shown that neither can
matter. Before anything makes `Span::read` leave less, the second has to be.
