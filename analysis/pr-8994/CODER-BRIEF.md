# Blind coding brief, PR 8994 (four review rounds, one pair each)

You are the blind coder for one unit of a review experiment. Each round
directory holds two attribution-stripped review reports, `A.md` and
`B.md`, of the same frozen head, and the brief both reviewers received
(`brief.md`, identical for both). Rounds 2 and 3 also hold the
adjudicated union of the previous round that both reviewers were
briefed with. A and B are the same two reviewers in every round. Read
nothing outside this directory: not the repository, not the PR, not git
history, not any log. Report anything else you happen to see.

Heads: round 1 `d9d5a7e59f`; round 2 `cc4635bb4c`; round 3 `9bd3450a7d`;
round 4 `e7e480d64c`.

For EACH round, code every finding of both reports:
- **BILATERAL**: both raised it, at any severity. Record severity
  divergence.
- **UNILATERAL A / UNILATERAL B**: one raised it and the other never
  mentioned it at any severity.
- **CONTRADICTIONS**: where the two reports disagree on a fact (for
  example, one says an item is fixed and the other demonstrates it is not).

A finding is a **tally candidate** iff ALL of:
(a) UNILATERAL and raised as MAJOR;
(b) defect class: code, test gap or contract/API. Doc-only or
    claim-only findings are recorded but excluded;
(c) dedup: findings tracing to one underlying defect count once;
(d) DEMONSTRATED by execution (red probe, mutant gone red, compile-fail
    pin, red CI row, measured wrong value). By-inspection findings are
    recorded but do not count;
(e) fair pair: neither review interrupted or truncated.

Return, per round: the bilateral headline, the bilateral list with
severities, the unilateral findings each way with severity and
DEMONSTRATED / BY-INSPECTION, the contradictions, the tally candidates
and the tally (+n A / +n B). Then the unit totals across rounds, and
unilateral MINORs at their own severity each way. Say what you read.
