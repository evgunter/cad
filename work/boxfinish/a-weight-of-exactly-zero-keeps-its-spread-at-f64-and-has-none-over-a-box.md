---
id: a-weight-of-exactly-zero-keeps-its-spread-at-f64-and-has-none-over-a-box
kind: issue
title: extent::Spread::weighted answers a point-zero weight and answers nothing for an enclosure about zero
status: open
opened: 2026-12-22
priority: P3
cost: E
---

Found by PR 9751's review (its sweep's patterns left out `point_value`).

`geom_brep::Spread::weighted` (`crates/geom-brep/src/extent.rs`) gives a
weight that is the point zero both bounds zero, and answers `None` for an
enclosure about zero. So a weight that is exactly zero at `f64` and has
width over a box keeps its term in one lane and ends the reading in the
other. It is one-sided: `None` is a refusal at every caller, never another
answer.

Read from the callers, it is reached at one: `topo::link::picture`'s
`meet_to_clear`, through `Dir::drawn`. `star::walk`'s `cut_reach` reads a
direction decided strictly inside its sector, so both its weights are
positive, and `Dir::drawn`'s doc says the same of its other callers. No
document was driven to it.

**What done is.** A zero weight's term dropped by structure or decided, at
every scalar; or `meet_to_clear` shown never to draw with one.
