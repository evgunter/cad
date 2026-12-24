---
id: a-path-sweeps-heading-is-a-bare-angle
kind: issue
title: a path sweep's heading is a bare angle, not a read of a direction in its profile's plane
status: open
priority: P2
opened: 2026-12-11
cost: M
---


## Finding

A path sweep stores `heading`, the direction in the profile's plane
that the path's left runs along, as a bare angle slot
(`crates/editor-core/src/node.rs:544`; DESIGN `[variables.kinds]`
shapes paragraph, "a path and a heading (a path sweep)"). It is the
same class as the revolve's axis, which PR 8952 (Ev, 2026-12-11) made
a read of a line of the profile rather than numbers: the heading
cannot be re-pointed at a piece of the profile, is not drawn, and does
not follow the profile when it is edited.

The fix follows 8952: `heading` becomes a `Direction2` read in the
profile's own coordinates — a straight piece's heading, the profile's
x or y axis, or the direction of a line of the profile — built on the
same kinds as SELFREF U7 (`a-revolves-axis-line-holds-a-point2-and-a-direction2`).
Found by the revolve-axis designers (both reports, PR 8952); filed by
the UX orchestrator.
