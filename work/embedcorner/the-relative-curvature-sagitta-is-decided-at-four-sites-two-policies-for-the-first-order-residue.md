---
id: the-relative-curvature-sagitta-is-decided-at-four-sites-two-policies-for-the-first-order-residue
kind: issue
title: A relative curvature's sagitta is decided at four K sites, and the first-order residue at a tie is charged at one (link) and conceded at another (injective)
status: open
opened: 2026-12-04
priority: P2
cost: M
---


## Finding

From PR 8142's review (B, Q1). Two germs parting one order down along a
ray are now decided at four sites:
- `MATERIAL_CUSP_SIDE`;
- `tied_vertex_parting` (`tied_vertex.rs`, `read_tie`);
- `LINK_SECOND_ORDER` (`link/second_order.rs`);
- `SELF_INTERSECTION_SECOND_ORDER` (`injective.rs`, `curves_off`,
  `tied_parted`).

Two policies govern the first-order residue:
- `link/second_order.rs` **charges** it to the reading (`Reading::charged`).
- `injective.rs`'s second-order arm **concedes** it. It decides the
  slopes equal at the band (`tied_parted`), or takes the rate from
  tier 3's End fold (`curving`), and states the concession in the module
  docs.

One germ question with two policies is a class finding, not a crossing:
neither is shown unsound.

## What a fix needs

One home for "two germs part one order down" that every site reads, and one
policy for the residue. Not reconciled in PR 8142 (the orchestrator's
ruling on its fix pass).
