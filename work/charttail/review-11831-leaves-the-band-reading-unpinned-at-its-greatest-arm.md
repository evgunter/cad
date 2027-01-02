---
id: review-11831-leaves-the-band-reading-unpinned-at-its-greatest-arm
kind: issue
title: The band reading's whole-period decision at the greatest arm is pinned by nothing, and its audit row and Cylinder-named rows are stale
status: open
opened: 2026-12-28
priority: P2
cost: E
---


Found by the FULL review of PR 11831 (`charttail/a-full-wall-is-a-band`), which merged with these left open. None is a wrong answer: the review ran about 240 aimed pairs at f64 and Interval and three ε, and found none.

- **The greatest arm is unpinned.** `as_bands` (`crates/topo/src/chart_region.rs`, about line 1663) decides a whole period at the window's greatest arm (`sup` from `chart_sup_arms_at`), as the PR body and `wrap_band`'s doc say. A mutation to the least arm leaves all 230 `chart_region::` and `turn_rows` tests green, the seam fuzzer at effort 50 included: the "hair short" row (about line 7650) uses `4e-9 / sup`, which is still in band at the least arm on every fixture. A row whose wall is short by a span past the band at the least arm and inside it at the greatest would pin it. Not soundness-critical, since a band read at the least arm still bounds both faces. Since `charttail/a-wall-is-a-slab` that row reads its short wall against the whole wall's slab and answers `PositiveArea`, so it pins the slab and not this. The greatest arm is still pinned by nothing: a wall read as whole at the least arm is read as a band or a slab where the walk would read it as drawn, and the lane that added the slab did not find a pose where those answers differ (it reasoned through a short wall against a pad in its gap, which refuses either way, and did not search).
- **The audit row is stale.** `docs/predicate-dimension-audit.md` (about line 911) names `cyl_wrap_whole` (now `whole_wall`) and says "at `r`" / `Exact(r)`; it is now the channel's greatest arm on any closed channel. `CylinderBand`'s margin moved from `Margin::of(h)` to `Margin::metered(h, across)` (about line 2560) and has no audit row.
- **Row names.** `ChartRegionRead::{CylinderWrap, CylinderBand, CylinderBandArea}` now escalate on a torus, a cone, a sphere or a closed net too (seen: `CylinderBand` on a torus at Interval). Their docs are already generic; the names are not. Renaming moves `turn_rows.rs`'s oracle rows.
- **Two answers to one undecided span.** The cylinder arm propagates `wrap_band`'s escalation (about line 2292); `as_bands` supersedes it and lets the walk answer (about line 1669). Defensible, but one wall escalates `CylinderWrap` through one door and the walk's row through the other.
- **No body-level row for a band round a torus's tube** (channel 1): chart level only. The 432-pose ring row is channel 0.
