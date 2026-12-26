---
id: a-blends-reach-refusal-holds-eight-gigabytes-at-sym
kind: issue
title: One refusal of the blend's reach holds eight gigabytes and more at Sym
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by the review of PR 10894, which measured it on that PR and on its base alike, so the PR is not the cause.

The blend's reach (`crates/sweep/src/blend/reach.rs`, `read_cells`) walks boxes over each face until every cell is certified or its budget is spent. At `Sym` two requests held:

- **A wholly inside void:** the block `[0, 4]³` less a sealed box `[1.9, 2.1] × [0.03, 0.08]²`, the edge `y = z = 0` blended at radius 0.5. It refuses, and the process peaks at 8.0 GB.
- **Two facing bands that overlap by about `1e-3`:** the unit block's two opposite top edges, radius just past 0.5. The process died under a 9 GB cap.

`crates/sweep/tests/review_reach_on_values.rs` builds both shapes at `f64` and at a dual (`Request::Void(0.03, 0.08)`, `Request::Facing`).

Nobody has traced what is held. A cell's corners are places, each its own unknown, so one guess is that every cell's reading adds nodes and forms that no later cell shares, and that the session keeps them all. `a-sym-session-bounds-what-it-holds-by-cache-and-ceiling-not-reach` asks for a session's ceiling; this asks why a reading that ends in a selection needs the symbols at all.

**Done when** both requests refuse in memory that does not grow with the cells read, or the row says what makes that impossible.
