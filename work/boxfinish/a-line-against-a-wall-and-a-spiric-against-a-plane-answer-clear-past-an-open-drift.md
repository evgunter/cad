---
id: a-line-against-a-wall-and-a-spiric-against-a-plane-answer-clear-past-an-open-drift
kind: issue
title: A line clear of a cylinder wall, and a spiric section clear of a plane, answer clear and leave the open drift on the log
status: dispatched
opened: 2026-12-24
priority: P2
cost: M
refs: [a-line-clear-of-a-plane-is-asked-whether-it-is-parallel-to-it]
branch: boxfinish/an-edge-that-stands-clear-of-a-plane-asks-no-parallel
---


Siblings of `a-line-clear-of-a-plane-is-asked-whether-it-is-parallel-to-it`,
in the same file (`crates/geom-brep/src/curve_face/pose.rs`). The wall's is
reproduced at the reader (PR 10738's review): a box of lines `0.5` m clear of
a unit cylinder, tilted by up to `1e-6`, answers `Apart` with its drift open.
The spiric's is read, and not reproduced. No document shows either yet.

Two more arms ask a drift first, and where it is open answer `Apart` from the
offset, which bounds the run whichever way it drifts. The open drift stays on
the log, so a leaf that holds a parallel nominal cannot certify:

- **a line against a cylinder wall**: the line's drift off the axis
  (`EdgeFacePose::AxisParallel`), then its offset. An edge beside a round
  hole, tilted by a parameter and drawn square, meets it;
- **a spiric section against a plane**: the two planes' tilt
  (`EdgeFacePose::PlaneParallel`), then the height.

The conic against a plane reads its miss first, and does not have it.

**Searched** for a decision in `curve_face` whose `Err` arm goes on to another
reading and answers. That does not match a reader that drops the error with
`ok()`, or one outside `curve_face`.

**Done** when each asks first whether the run is clear, through the reader
door, as the line against a plane does.
