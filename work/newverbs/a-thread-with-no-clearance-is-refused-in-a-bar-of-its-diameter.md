---
id: a-thread-with-no-clearance-is-refused-in-a-bar-of-its-diameter
kind: issue
title: A shank's thread with no clearance is refused in a bar of its own diameter
status: open
opened: 2027-01-02
priority: P2
cost: E
---

`pncad::thread` with a clearance of zero cuts a thread whose crest lies in
the bar's own wall, and the subtraction is refused: `CurvedPairUnsupported`
at `ScrewStand(Along)`, on an M6 and an M8, at 1e-9 and at 1e-6. At 1e-6 a
clearance of 0.01 or 0.02 mm is refused too, by `ScrewStand` in its band,
and 0.03 mm is built.

PR 12428 makes the crest a true cylinder so that such a shank joins its end.
After it lands, run the call with no clearance, and take the sentence on it
out of `docs/GUIDE.md` 3.4 if it builds.
