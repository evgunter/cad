---
id: a-cylinder-wrap-read-forward-answers-no-band-from-an-undecided-span
kind: issue
title: A cylinder wrap whose span is not decided forward answers no band, and drops the reading
status: open
opened: 2026-12-26
priority: P2
cost: E
---

`chart_region::wrap_band` (`crates/topo/src/chart_region.rs:2329`) reads a row's span
forward (`ChartRegionRead::CylinderWrapForward`). Undecided, it answers `Ok(None)`,
no full band, and drops the reading: a span that is not decided forward is near
zero, so it is no whole turn.

At one number that holds. Over a box it holds unless the box is so wide that the
span runs from near zero to a whole turn: a member of it may be a band where the
box says there is none, with nothing on the record. No such box was drawn, and by
reading none narrower than a turn is one. Found by the review of PR 11310.

Done when a draw of boxes that wide shows no member that is a band, or the reading
stays where the span's upper end reaches a whole turn.
