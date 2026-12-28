---
id: a-path-leg-past-the-radius-bound-is-refused-for-being-an-ellipse
kind: issue
title: A round ellipse leg of a path, past the radius bound, is refused for being an ellipse and told to become the arc that is then refused for its length
status: open
opened: 2026-12-27
priority: P3
---

`PlanarChain::legs_in_form` (`crates/profile/src/path/open.rs`) lets a circle's
arc stand in for a nearly round ellipse arc, and reads each leg with `.ok()`. A
leg whose longer semi-axis is past the bound (`seg::length_within_reach`, 731 km
at ε = 1e-9) is no segment there, so it keeps its ellipse, and `path_legs`
(`crates/editor-core/src/eval/wire.rs`) refuses the path sweep as
`PathSweepRefusal::EllipseLeg`: "draw the leg as a line or a circular arc". That
circular arc is then refused for its length. The review of PR 11879 found it, with
a round leg of 1.1 times the bound.

No body is lost: a square swept along an arc of 0.5 to 5 times the bound was
refused for its edges' centres before that PR too.

**What would close it.** `legs_in_form` answers which leg is past the bound, with
its `PastReach`, and the path sweep refuses it by that name. That is a refusal of
its own through `PathSweepRefusal`, its words, its Python tag and the census of
refusals, which is why it was not done in PR 11879.
