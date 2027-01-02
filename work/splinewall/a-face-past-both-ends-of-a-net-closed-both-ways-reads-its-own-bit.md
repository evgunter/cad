---
id: a-face-past-both-ends-of-a-net-closed-both-ways-reads-its-own-bit
kind: issue
title: A face from end to end of a spline net closed both ways, its closed side one point, reads its own bit as its side
status: open
opened: 2027-01-02
priority: P3
cost: E
refs: [a-closed-collapsed-side-has-no-turn-or-side-reading]
---

By reading; none was built. Found by the review of PR 11668.

Take a spline net closed in both channels, one of its sides one stored point: a
tube that closes on itself and is pinched to a point once, as a horn torus is.
The sides at its two ends are that one point. `net_poles`
(`crates/topo/src/spline_trim.rs`) does not call them poles, since the chart
closes across them. `decide_joint` (`crates/topo/src/pcurves/decision.rs`)
turns a joint along either of them by the face's own sense bit all the same.

So a face that runs from the one end to the other closes under either bit, and
`chart_side` answers the bit that it was lifted by: check 6 agrees with a wrong
one. With a window in it, the face is not held to `one_outline` either.

## Fix

Tell the two ends apart by the chart and not by the place, as a horn's cusp is
(`at_poles`), and let `net_poles` answer for such a net.

P3: latent, and no operation is known to build such a net. An import could
state one.
