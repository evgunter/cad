---
id: a-measure-merges-free-instances-into-one-relative-freedom-component
kind: issue
title: A measure reading faces of two unmated instances merges them into one A9 relative-freedom component
status: open
opened: 2026-10-03
priority: P2
cost: E
design: true
---

`mate::relative_freedom_components` (`crates/editor-core/src/mate/solve.rs:659`) walks `Node::inputs()`, so a `Measure` whose refs read a face of each of two unmated instances joins them: measured on main by a probe (two instances, then a measure reading one face of each), the partition goes from 2 components to 1 and the roots from `[inst0, inst1]` to `[measure]`. A measurement fixes no pose (A9, `crates/editor-core/ASSEMBLY.md`), and the partition is public through Python's `relative_freedom_components`.

`mate::spaces_with` (`solve.rs:473`) already treats a measure or assertion as space-free ("a number, which lives in no space"), so the two walks disagree. The fix is not "A9 excludes every read": a face frame read off instance A's face carries A's pose (a body sketched on it moves with A). A9 should run over every edge but stop at nodes whose value is space-free (Measure, Assertion), as `spaces_with` does.

Found by a designer on `[ev]` PR 3929 (round 2, the edge-typing question); it lands with or after whichever reference shape that PR settles.

## Re-pointed from the D10 hold (2026-10-08)

Waits on `measure-is-an-operation`, not on the whole program: relative_freedom_components walks Node::inputs(); unit D makes a Measure an operation defining an observed scalar only assertions read, which removes the edge. (INTENT's re-homing of the parked rows, `work/intent/log.md`.)

## Re-homed at RECIPE's close (2026-10-11)

Moved to MSOLVE, which owns `mate/*`. The trigger fired (`measure-is-an-operation`, PR 4355), but the edge it was expected to remove is still read: `relative_freedom_components` (`mate/solve.rs:842`) now walks `Doc::upstream_of`, which collects a node's operand reads (`doc.rs`, `operand_rows`), and a measure's selections are operand reads. That is from reading the code, not from a probe: re-run the probe above first, then either fix it (stop the walk at space-free readers, as `spaces_with` does) or close the row with the probe's output. Stage 3's `a-placement-is-the-bundle-of-mates` rewrites this walk (gauges and the spanning tree retire), but it is parked behind stage 4, so a fix now is not wasted.

## Vetted (2026-12-09): a design question is open

Still holds on `origin/main` at f1ad5e4675, read from the code (no probe
run; the lane had no local build). `mate::relative_freedom_components`
(`crates/editor-core/src/mate/solve.rs`) couples every node to each of
its `Doc::upstream_of` reads, so a `Measure` or an `Assertion` that
reads faces of two unmated instances still joins them. `mate::spaces_with`,
the walk this row contrasted it with, no longer exists, so no
code-level precedent for stopping at space-free nodes remains.

Marked `design: true`. The fix changes what A9 says, not only the code.
`crates/editor-core/ASSEMBLY.md` A9 reads "connected components of the
recipe under its reads (`Doc::upstream`)", and A12 says "A9's partition
runs over reads". Stopping the walk at space-free readers changes that
clause. It also leaves open questions with more than one viable answer:
- which nodes are space-free (`Measure`, every `Assertion`, or also a
  clearance assertion, which reads two bodies);
- whether a placement whose value expression reads a measure couples to
  what the measure reads;
- where a measure node itself lands in the partition (its own component,
  or none).

Weigh this with designers before a lane builds it, and put it to Ev if
the A9 wording is Ev's.
