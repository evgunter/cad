---
id: the-failure-arms-guard-spells-the-certifying-vectors-predicate-a-second-time
kind: issue
title: The drive's failure arm spells the certifying vector's predicate a second time
status: closed
pr: 9227
opened: 2026-12-13
priority: P4
cost: E
closed: 2026-12-14
---


Found by the delta read of PR 8455 (parted gate), 2026-12-13.

The drive's failure arm settles only a node the certifying vector
holds (PR 8455's fix: a failed assertion with a turned record no
longer certifies). The guard spells `certifying_vector`'s predicate
(which rows the vector keeps; it drops assertion rows) a second time in
`crates/editor-core/src/drive.rs`, where a comment in the earlier code
said the predicate was "spelled once so the two cannot drift". One
home: the arm asks the vector, or both read one function. Row that
holds the behaviour:
`drive::tests::a_failed_assertion_with_a_turned_record_is_unsettled`.

## Done

PR 9227. The predicate is one private `certifies(doc, node)` in `crates/editor-core/src/drive.rs`; `certifying_vector` retains by it and `classify_replay`'s failure arm guards on it, so there is one home and no second reader to drift. `a_failed_assertion_with_a_turned_record_is_unsettled` stays green and reds when the arm stops consulting the predicate (guard replaced by `true`, checked locally and reverted).
