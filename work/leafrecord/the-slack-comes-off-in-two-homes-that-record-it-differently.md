---
id: the-slack-comes-off-in-two-homes-that-record-it-differently
kind: issue
title: A slack is taken off a reading in two homes that leave different records
status: open
opened: 2026-12-28
priority: P2
---

At a corner whose two vertices stand a slack apart, a side of a face counts only where the slack cannot take it back. Two
places take the slack off and let the band decide what is left:

- `link::metric::settle_held` (`crates/topo/src/link.rs`), of a distance: it records the band's verdict and then the moved
  one, and leaves an escalation where the moved one is in band (`Refusal::Moved`). For a length that is a bound from
  below (a curvature charge) it escalates, since "no slack hid a side there".
- `geom_brep::conic_bend_over` (`crates/geom-brep/src/conic_bend.rs`), of the height that a conic is shown to rise off a
  plane: at a point it records nothing where the slack leaves the height short (`BendOver::WithinSlack`), and over a box
  one open reading where some member may be shown its side. The height is a bound from below too, and there it answers
  that no side is shown.

So a curved wall and a plane at one corner follow different rules for the same event. No corner is known where that gives
two answers: 9,552 drawn readings of a flat side that runs into a round wall at the shared corner are alike on main and
with PR 11980.

**Where to look next**: `bound_side.rs`'s `witnessed` and the jet's `settle_as`, for the fault that PR 11980 cured in the
plane's arm, a box that parts from its members over the slack with nothing open.

**What a closer height would give.** On an ellipse the shown height is far under the true one. With semi-axes 5000 and
1500 and a slack of 0.3 zeros, the edge rises 2.9e-7 and is shown 1.003e-8, which the slack takes back: no side is read
of an edge that stands 290 zeros off. A closer bound moves an answer there, so it is a change of its own.

**Done** when both homes leave one record for the event, or the difference is argued where they stand, and the two other
readings have been asked for the same fault.
