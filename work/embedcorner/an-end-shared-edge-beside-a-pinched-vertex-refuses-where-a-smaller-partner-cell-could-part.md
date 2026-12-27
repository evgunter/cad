---
id: an-end-shared-edge-beside-a-pinched-vertex-refuses-where-a-smaller-partner-cell-could-part
kind: issue
title: An End-classed shared edge beside a pinched plane vertex that reads Structural refuses at once in end_exit, where a smaller partner cell could have been parted
status: open
opened: 2026-12-07
priority: P3
cost: M
refs: [8651]
---


## Finding

PR 8651 (`embedcorner/pinched-plane-vertex`, merged at `da10a7fa3f`) makes `present_plane` refuse `Structural` on a plane face pinched at a vertex where no reading reads it:
- no walk;
- edges at the vertex its walks do not pass as two a visit;
- a spike or slit sector.

Before that PR, the face read `Local` and the pair was split.

Review B of that PR asked whether the new `Structural` reaches `end_exit`'s refuse-when-stuck (`crates/topo/src/injective.rs`, `end_exit`). The lane answered that it does:
- An End-classed shared edge beside such a face now refuses at once, where `Local` split before.
- With the pinched face's carrier as ψ, `second_order_edge` needs only the partner's pieces. A smaller partner cell could therefore have been decided `Parted`.

So this is a **loss of reach, not of soundness**: a refusal is typed where a split might have certified.

No row pins the exit now. Beside a tangent contact the certificate reads the contact's point first (`docs/DESIGN.md` `[topology.tiers]`, decision 5 of PR 8533). On the presentation fixture, `an_end_beside_a_pinched_vertex_refuses_at_its_point` in `presentation_rows`, two planes have no relative curvature there, so the pair refuses `TangentContact` at the point, walk or not, before `end_exit` reads the stuck face. A pin needs a curved partner whose end reads undecided over the cell and passes at its point.

**What a lane needs to establish:**
- Is the shape reachable from a built body? No witness is known: the pinched face's `Structural` arms are fail-closed guards for shapes that a consistent walk does not build.
- If it is, should `end_exit` split on the partner's side when only one face's presentation is `Structural` and ψ is that face's carrier?
