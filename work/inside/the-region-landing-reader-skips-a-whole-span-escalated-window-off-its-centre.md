---
id: the-region-landing-reader-skips-a-whole-span-escalated-window-off-its-centre
kind: issue
title: region::landings skips an Escalated window whose centre lies off the leg, reading it as a root in band of an end, whatever the window's width
status: closed
opened: 2026-11-25
closed: 2026-12-23
---


Found by `inside/face-door-spline-arm` (the face door's spline arm).

## What

`crates/topo/src/region.rs`, `landings`: a `MeetRefusal::Windows` of
`Read::EdgeOverLeg` is passed to `set_aside_unless`, whose skip rule
reads every `CrossWhy::Method { fault: MeetFault::Escalated(_), .. }`
window as "a root in band of the edge's end, the window's centre" and
drops it when `edge.at(mid(window))` lies off the leg's section or past
its end. The rule holds for the placement's windows (`cross::place`'s
`PlaceWhy::End`, a band's reach about a root). It does not hold for a
window that is a whole span or a stretch: its centre says nothing about
where the meeting lies.

The ring composite's whole-span band refusal was `Escalated` on that
branch's first spelling, and the region read a tangent leg as no meeting:
`torus_region::tests::a_spline_patch_reaching_a_crest_reads_no_wrong_side`
answered a wrong side at `(0.021, π/2 + 10⁻⁹)`. The composite now maps it
to `MeetFault::Touch`, which the rule does not skip.

## Not checked

Whether another arm of `curve_face::cross` answers a whole-span or
wide `Escalated` window that reaches this rule: a method with nothing
local (`Walked::whole`, e.g. a line × torus ladder's escalation through
`RootRefusal`), or a pose rung's window (`CrossWhy::Pose`, not skipped).
The skip should read the window's kind (`PlaceWhy::End`), not its
`MeetFault`.

## Closed (2026-12-23)

Branch `inside/ruled-face-spline-bounds`. The rule no longer reads a
window's centre. `region::meetings` reads a window at its middle with a
reach that covers all of it (`window_middle`), so any window, a whole
span's included, is no meeting only where every point of it is off the
leg or off the leg's section, and otherwise is an unread meeting that
sets the path aside unless it is decided farther than the closest
crossing. That needs no word on the window's kind, so `Touch` is read
by it too. A pose rung's window is still set aside whole.
`a_spline_patch_reaching_a_crest_reads_no_wrong_side` still holds.
