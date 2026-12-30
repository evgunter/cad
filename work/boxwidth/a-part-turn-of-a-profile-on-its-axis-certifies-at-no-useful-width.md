---
id: a-part-turn-of-a-profile-on-its-axis-certifies-at-no-useful-width
kind: issue
title: A cone, a countersink, a drill tip or a lemon revolved through a part turn certifies at a half width of 1e-12 and at none from 1e-7 up
status: open
opened: 2026-12-27
priority: P2
cost: E
---

Found by the review of PR 11855, on main too, with no change by it.

**The documents**: a profile that meets its axis, revolved through 1 rad, one length of it the
box: a cone (radius the box, height 1.5), a countersink, a drill tip and a lemon cut short, upright and
turned by 1.1 about (1, 2, 3). They are `rv_docs.rs` on `boxfinish/probe-review-11855`
(`crates/editor-core/tests/`), with `angle` 1.

**Measured** on that PR's head, ε 1e-9, four leaves at most: at a half width of 1e-12 each certifies in
one leaf. At 1e-7 none of the eight does: `Budget { Leaves }`, the revolve's own node left
`Undecided`. The review found the same at 1e-4. A whole turn of
the cone, the countersink and the drill tip certifies at both. One of the lemon, its top height the box,
does not at either, in 48 leaves (the review's run).

**Not read**: which reading is open.

**Closes when** the eight certify in one leaf at 1e-7, or the reading that is open is named and is
wide for a reason.
