---
id: a-copy-left-out-of-the-seam-gates-walk-is-unread-where-a-turn-is-under-the-band
kind: issue
title: The seam gate's walk leaves out copies half a period away unread, which is sound only where half a turn at the least arm is over the band
status: open
opened: 2026-12-27
priority: P3
cost: M
---


Found in the review of PR 11781 (`charttail/a-copy-a-period-over`), finding Q2.

## What it is

`copies_near` in `crates/topo/src/chart_region.rs` chooses which copies of B the seam gate reads: every whole number of periods that brings B's outer hull within half a period of A's in a closed channel. It counts them off the hulls' ends at `f64` with `Period::turn_from`, which `crates/geom-core/src/period.rs` (the `Period` doc) says decides nothing. An `Empty` answer rests on every copy that is read being `Empty`. A copy that is left out is not read at all.

Rounding moves the ends of the walk by a few ulps of the period, so a copy left out stands at least half a period (less those ulps) from A's hull in that channel. In metred coordinates that is half a period times the window's least arm. Where that exceeds the band, the copy is apart, and reading it would answer `Empty` too. So the count decides nothing there.

Where half a turn at the least arm is under the band, nothing checks that. Examples are a cone window within about `ε/π` of its apex, or a wall whose whole turn is under `2ε`. A copy that is left out could then touch A within the band and go unread. For rectangles, and for any outer that is convex in the channel, the nearest copy that is read is at least as near and refuses first, so the answer is still a refusal. For a non-convex outer, a farther copy can be the nearer polygon.

## What would close it

- A decided row for "half a period times the least arm is over the band" (`ChartRegionRead`, beside `SeamSpan`). Where it is undecided or fails, read every copy whose hull meets A's band, or refuse.
- Or have the walk keep going until the next copy's hull is decided apart by the band.
