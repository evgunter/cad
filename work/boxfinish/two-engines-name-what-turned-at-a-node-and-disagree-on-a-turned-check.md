---
id: two-engines-name-what-turned-at-a-node-and-disagree-on-a-turned-check
kind: issue
title: Two engines answer what turned at a node, the drive's turn_at and vdiff's diff_verdicts, and they disagree on a turned check; the parity test reads a third way
status: review
opened: 2026-12-12
priority: P1
cost: M
branch: boxfinish/turn-engine
pr: 9101
---


Found by the review of the parted gate (PR 8455, 2026-12-12).

`crates/editor-core/src/drive.rs`'s `difference` and `turn_at` name a
leaf's turns for `FlipEvidence`: the first difference along the whole
record (`resolve::first_difference`, checks and every candidate read),
then `resolve::first_turn` along the choices. `resolve/vdiff.rs`'s
`diff_verdicts` names the resolver's turns for `FlipSet` and
`NodeVerdictDelta`: `first_turn` along the choices only, through
`path_in`, which holds no record for a failed node.

**They disagree.** A node whose records agree in every choice and
answer one check with the other sign is a named turn in the drive
(`Turn::Verdict { role: Check, .. }`, `drive::tests::a_turned_decision_names_its_predicate_and_role`)
and no flip in `diff_verdicts` (`FirstTurn::Agree` along the choices).
A node that failed after a turned decision is a turn in the drive and
a standing difference with no flip in `diff_verdicts`.

A third reading: the lane-parity test
(`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`)
finds its first difference over verdicts alone, with no marks.

One question, "what turned at this node, between two runs", answered
three ways; the resolver's `Diagnosis::PredicateFlip` and the drive's
evidence can name different decisions for one pair of runs. What one
engine both should read is the row's question. (BOXFINISH parted-gate
lane)

## Built (PR 9101, 2026-12-13)

One comparison, `resolve::compare` / `compare_at` (`resolve/vdiff.rs`),
over the two runs' records through `record_in`: the branch along the
choices, the checks over the stretch before the branch's first
difference, each read to its first difference, beside where the whole
records first differ; a check's turn is a turn only where the whole
records first differ at it. The resolver reads the branch alone, failed
nodes included (`path_in` is gone). The drive names the branch's turn,
then the checks'. The parity test gates on the vectors and names
through the comparison. `first_difference` and `first_turn` are
deleted. The same-named skip stays with
`hand-written-box-filters-steer-the-first-turn-unmarked` (DOCTAIL).
(BOXFINISH turn-engine lane)

**At a side-reader node, the checks can name an attempt (PR 9101's
review, 2026-12-13).** `topo::side_reader::cast_aims` climbs aimed rays
under `checking`. Each ray logs the same `side_at_infinity*` names, and
an abandoned one (`Aimed::SetAside`) leaves its checks on the node's
record. So the comparison's checks part can name a check of an
abandoned ray as the node's turn: an attempt, not the reader's answer.
Measured 0 times over editor-core's suite (all 18 real check turns are
`dihedral_sign`). What closes it is PR 8457 (the reader door): an
abandoned attempt leaves nothing on a node's record, pinned there by
`an_attempt_leaves_no_step…`. (BOXFINISH turn-engine lane)
