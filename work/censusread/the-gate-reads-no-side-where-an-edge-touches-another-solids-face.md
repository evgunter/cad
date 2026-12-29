---
id: the-gate-reads-no-side-where-an-edge-touches-another-solids-face
kind: issue
title: The gate passes two solids that overlap where a recorded edge of one touches a face of the other inside both
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
refs: [declared-only-meetings-clear-at-the-census-gate-unread, census-cross-solid-curved-pairs-undecidable-on-shell-results]
branch: censusread/gate-edge-face-sides
---

**The body.** The ball of radius 1 about the origin, wholly inside a prism
along `z` over the outline (-5, -5), (5, -5), (1, 0), (5, 5), (-5, 5). The
prism's reflex edge through (1, 0) touches the ball there, inside the edge
and inside the ball's face. The two are one body of two solids, with a record
of that edge and that face. `finish` passes it. The census refuses it, for
the reach of the prism's flat faces against the ball and not for the record.

The gate confirms the point (`confirm_edge_face`, by `point::edge_touch`) and
reads no side there. For one solid it does: `inside_edges::touches_inside_edges`
hands the point to `self_link_verdict`. Between two solids nothing does, since
`read_self_touches` is of one solid, and the sites that `census_with` reads
between two are the census's.

**Main does the same**, so this is no regression. No operation is known to
mint such a record on two solids that overlap: the body is made by hand.

**What it takes.** `TouchSite::links` already builds both links of a
`TouchSite::EdgeAtFace`, and `rest::meet` reads them: a wedge against a round
face. The gate would ask that of each edge–face record between two solids that
`point::edge_touch` places. It is beside, and not part of, the points that two
solids share at a vertex or a crossing, whose sides the gate leaves to the
placement of whole pieces
(`census-cross-solid-curved-pairs-undecidable-on-shell-results`). The rule is
in `crates/topo/README.md`, C2.

**Repro**: `rsprobe efgate` on `censusread/record-sides-review-probe`
(`7fa27ca763b`).
