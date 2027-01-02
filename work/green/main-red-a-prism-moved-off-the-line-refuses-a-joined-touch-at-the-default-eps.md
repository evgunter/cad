---
id: main-red-a-prism-moved-off-the-line-refuses-a-joined-touch-at-the-default-eps
kind: issue
title: main red at the default ε: three_solids_on_one_line::a_prism_moved_off_the_line_builds_or_escalates_typed_in_every_member_order refuses JoinedTouchUnsettled
status: open
opened: 2026-12-29
priority: P2
cost: M
---

`crates/topo/tests/three_solids_on_one_line.rs`,
`a_prism_moved_off_the_line_builds_or_escalates_typed_in_every_member_order` (slow set)
is red on main `a299242ca` at the default ε, with every other row of its module green
(probe run 52618694895):

```text
one prism moved 100ε, member order [3, 1, 2, 0]: step 3 refused JoinedTouchUnsettled {
  operand: A, solids: [SolidKey(1v1), SolidKey(2v3)], faces: [FaceKey(3v1), FaceKey(15v3)],
  finding: CensusUndecidable { .. "they touch where a face of one, seen from the touch, has
  corners or edges too nearly in line to trace at this tolerance ..", reason: MayOverlap } }
```

The refusal is typed, and the row does not list it among those it accepts
(`three_solids_on_one_line.rs:1604`). Not traced: whether the row should accept it, as the
two solids stand 100ε off one line, or the reading should decide it, is open. The nightly
of 2026-12-29 at `ea04d4236` does not list it, so it is from that day.
`main-red-a-prism-moved-off-the-line-builds-no-vertex-at-meet-at-1e-6` is the same row at
ε 1e-6, with another failure.

## Done

When the row is green at the default ε.

## 2027-01-02, at the least ε (IMPORTGATE)

Red at 1.37e-12 in the same words, on main `00023a7daf5` and on `f4e1aa9ab2c`, the main before PR 12424.
