---
id: two-crossing-pairs-sharing-both-vertices-refuse-non-manifold-result
kind: issue
title: Two crossing pairs that share both vertices refuse NonManifoldResult, reasoning from one result vertex the cone split may have overtaken
status: closed
opened: 2026-11-11
closed: 2026-12-24
priority: P3
cost: M
---

Found by designer C on fork `shared-vertex-pairing` (2026-11-11), reading the code; not measured.

`crates/topo/src/boolean/insert.rs` refuses `NonManifoldResult` when two crossing vertex pairs share both their vertices. Its doc reasons from a single result vertex. Since `zip::split_cones` (a pinch is one vertex per cone, Ev on PR 4057), the result's vertices are read per cone downstream, so that premise may no longer hold. Under the fork's first ruling (pairing along the lead vertex's In arcs, since withdrawn; the row's `## Decided, revised` on `shared-vertex-crossings-that-tie-or-interleave-are-unprobed` replaced it with the kept-side start and a joint choice of starts at a shared vertex), C read this as the one place where pairs' runs could nest across pairs. Under the revised rule it is still the one place two pairs' runs share both vertices. `four_pairs_battery` does not reach it.

**Done when** a witness reaches it, and the refusal is either shown honest or retired with the shape built and pinned.

## Closed (2026-12-24, tracker clean-up): merged into `non-manifold-result-calls-a-buildable-solid-permanently-unrepresentable`

Both rows ask whether `NonManifoldResult` is honest at the site that raises it, one of its words and one of its premise. The question is carried there.
