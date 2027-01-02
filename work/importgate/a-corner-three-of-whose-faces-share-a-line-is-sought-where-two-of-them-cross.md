---
id: a-corner-three-of-whose-faces-share-a-line-is-sought-where-two-of-them-cross
kind: issue
title: step-import places a corner of four faces, three of which share a line, where two of those three happen to cross, metres away
status: open
opened: 2027-01-02
priority: P1
cost: E
---


Found by PR 11562's review (`review/PR-11562/vertex-1.53m/` on
`importgate/review-two-bands`).

Two wedges of different angle stacked on one corner line, turned off the axes
and printed to 7 or 8 digits. Where they meet, a corner is on four planes, and
three of them share the corner line. At those digits the three no longer share
it exactly: one crosses the other two's line at a sine of about 1e-8, metres
from the corner. `rooted` (`crates/step-import/src/build.rs`) took the first
crossing that reads as one and did not ask the fourth plane, which crosses at
the corner. The file was then refused as one whose "statements miss each other
by 1.5 m", and up to 27 m.

No wrong body came of it: a crossing beyond the file's band always refuses.

## PR 11743 cures it

PR 11743 (`importgate/holes-in-spline-walls`) has `rooted` read every crossing
and take one that the file agrees with. Ten such bodies, each printed to 8 and
to 7 digits, and the review's own file were read with its head
(bbffe29c6215) at 1.37e-12, 1e-9, 1e-8 and 1e-6: none is refused as missing by
metres, and at 1e-6 all 21 read.

Those that still refuse at a finer ε do so for what
[`a-corner-of-four-faces-printed-coarser-than-eps-has-no-point`](a-corner-of-four-faces-printed-coarser-than-eps-has-no-point.md)
says.

## Done when

PR 11743 is on main, and with it the test that holds this:
`crates/step-import/tests/a_corner_on_a_line_three_faces_share_reads_back.rs` as
commit 0c3747c4471 has it, which also moves the helper `rounded` to
`tests/common/step_text.rs`. It passes on PR 11743's head at the four ε, and
fails on main at 1e-9 and 1.37e-12.
