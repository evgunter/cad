---
id: two-readers-of-a-collapsed-arm-have-no-test-of-their-own
kind: issue
title: Two readers of a march's collapsed arm have no test that turns red when they alone stop asking the trace's gate
status: open
opened: 2027-01-02
priority: P4
cost: E
---

Found by the second review of PR 11490, by reading. Both readers are right today.

PR 11490 split `SsiError::ArmCollapsed` out of `Escalated`, and each reader that
matched `Escalated` and let the rest fall through now asks
`SsiError::trace_gate`. Two of them could go back with no test turning red:

- `neither` (`crates/geom-brep/src/ssi/ends.rs`): a collapsed arm would be
  answered as `ShortBranchUncertified` or `MarchStepInBand`, and not as itself.
- the spline wall's read at the file's band, in `round_against_wall`
  (`crates/step-import/src/build.rs`): the arm would fall to `march_refused`,
  which escalates too, so the file's ambiguity would be lost without a word.

## Done when

A test hands each of the two a collapsed arm, and turns red when that reader
alone matches `Escalated` again.
