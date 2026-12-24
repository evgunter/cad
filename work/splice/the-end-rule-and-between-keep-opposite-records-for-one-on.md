---
id: the-end-rule-and-between-keep-opposite-records-for-one-on
kind: issue
title: The end rule and between keep opposite records for one certified run, and one predicate name asks two bounds
status: open
opened: 2026-12-23
priority: P3
cost: E
---


## Finding

Found by the ONEROUND delta review of PR 9825 (`review/PR-9825/delta-2.md`,
n1 and n3, on `oneround/review-main-reds-aeff7ab9`). Since PR 9825 both
readers walk a run's pieces by one walk,
`carrier_distance::walk_pieces`
(`crates/geom-brep/src/curve_face/carrier_distance.rs`).

- **One certified run, two records.** The end rule
  (`run_within_reading`) splices an `On` run's record, escalations
  included; `between` supersedes the same record on `Stays`. Of 71,134
  `On` runs in the review's draw, 34,740 left a `curve_face_end_run`
  escalation from a piece whose bound did not decide and whose halves
  then did. By `between`'s reason ("a definite answer rests on the
  halves"), the end rule's record holds escalations its answer does not
  rest on. The end rule's rule is main's (PR 9953) and unchanged; the two
  now stand in one file with no reason given for the difference. Decide
  which rule the end rule's `On` takes, or say why it differs.
- **One predicate name, two bounds.** `curve_face_end_run` decides a
  piece's bound against the zero, and the bound scaled by
  `zero/escalate` against the escalation (a gap piece's settling): the
  margin recorded for the second is a tenth of a length. `between` had
  this alone before PR 9825; the end rule's stream now carries it too. A
  name of its own for the second would keep the recorded margins whole.
