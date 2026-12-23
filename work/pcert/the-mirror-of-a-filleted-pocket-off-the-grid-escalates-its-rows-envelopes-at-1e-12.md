---
id: the-mirror-of-a-filleted-pocket-off-the-grid-escalates-its-rows-envelopes-at-1e-12
kind: issue
title: The Interval mirror of the rounded pocket, every edge filleted, off the grid, escalates its rows' envelopes at ε 1e-12, up to 1.54e-12
status: open
opened: 2026-12-23
priority: P2
cost: M
---


`crates/sweep/tests/band_closed_mixed_chain.rs`,
`every_edge_of_a_rounded_pocket_filleted_is_embedded_in_every_pose` (slow
set), is red at `CAD_TOLERANCE_EPS=1e-12` at `Interval`: the mirror pose
does not finish (`a mirror keeps it finished: NotFinished`), its rows
refused at `pcurve_envelope` with every enclosure starting at 0. Both
scalars build at the default ε.

Measured 2026-12-23, by asking the mirror alone:

| | on the grid | off the grid |
|---|---|---|
| main `6bfdbfd029` | `155v3`, hi 1.096e-12 | 8 rows, up to 1.891e-12 (`156v3`) |
| `pcert/mirrored-images` | builds | 8 rows, up to 1.543e-12 (`156v3`) |

The rows are the shared arcs of the fillets' cylinders and tori. That
branch stopped squaring the enclosure frame a second time, which is the
whole gain here; intersecting the stored frame with its squaring gives
the same digits, so the stored frame is already the tighter. What is left
was not traced. The likely start is the azimuth's phase, whose enclosure
is about 2e-12 wide on the cylinders.

Completion reports the first refused row of each face alone, so two lists
of refused rows can name different halves with no row wider.

**A candidate cause: a mirrored frame is wider than a stored one.** PR
10002's review measured 2000 random frames at `Interval`: the widest entry
of a frame read off its `f64` numbers is 1.3e-15, and of its mirror image
1.5e-14, about ten times that. A mirror derives its rows on the wider
frame. Not traced to these rows.
