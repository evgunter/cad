---
id: two-wide-circles-tilted-within-the-band-over-their-arcs-refuse-a-touch
kind: issue
title: Two circles whose planes part by less than the band over the arcs used, and by more across the whole circles, refuse the touch between the arcs
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by the review of PR 10814 (ATREST's `atrest/corner-in-a-touchs-arc`).

Two short arcs of wide circles touch. Their planes lean by up to half an ε over
an arc's length, so the arcs are coplanar for everything that is read of them.
Across a whole circle, `10` to `1000` times as wide, the planes part by more
than the zero. `curve_pair::carriers_meet` then refuses, though it asks only
the stretch about the touch: the pose is of the whole circles.

In 4,000 random pairs at ε 1e-9 the touch was undecided in 15% where the wider
radius is up to ten times the arc's length, in 55% to a hundred times and in
72% to a thousand. With the planes parallel it is read.

**What it costs.** A refusal, never a wrong answer. The census leaves a corner
at an end in such a touch unread where that pair matters.

**A fix**: whether two conics lie in one plane is read over the spans asked, as
`EdgePairPose::SpanClear` reads how far they are apart.

**Closes when** the arcs of that survey (lengths `0.01` to `0.3`, radii one to a
thousand times that, a lean of up to `0.5ε` over the length) read their touch.
