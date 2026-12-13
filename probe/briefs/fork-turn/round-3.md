# Round 3: the same point, one question under it

The three replies to round 2 are beside this file, verbatim, as
`round-2/A.md`, `round-2/B.md`, `round-2/C.md`. Read the other two in
full.

Positions crossed again on the one point. Two replies now hold "every
check answered with the other sign on the shared stretch, until the
check sequences fall out of step" (one of them keeping each distinct
predicate-and-signs once, the other listing in order and leaving a
count to the wording). One reply moved back to "the first check
difference only".

The replies rest on two statements that cannot both be true as
written:

- "A check steers nothing, so after one turns the next is still asked
  of the same partial build", and where a turned check does change
  which checks follow, "the sequences fall out of step and the list
  stops there".
- `Role::Check` promises that a check cannot change what is BUILT, not
  that it cannot change which CHECKS follow: `k_stats::checking`'s doc
  says a decision taken inside a check "only feeds that check", so a
  validator whose inner reading turned can take another route through
  its own later readings, and under a shared predicate name that shift
  reads as turns, not as the sequences falling out of step.

Settle this against the tree, not against each other. Find the code
that runs under `checking` and reads a decision's sign to decide what
it asks next (the side reader's rays and the at-rest doors are where
the role's own doc points). Then say:

1. After a check turns at a node, are the checks that follow the same
   questions in both runs? Always, never, or by which rule?
2. For an entry past the first difference: what does naming it claim,
   and is that claim true in every case you found?
3. Given 1 and 2, what the checks' part holds, and what the drive
   names beside the choice.

If the answer to 1 moves you, say so plainly; if it does not, say why
the claim in 2 still holds.

## What to send

ONE message to the orchestrator (`send_message`,
`session_id: session_013QoYWYDafoXFXBkoDoWM5w`), 80 lines at most,
unsigned, in the same two sections: `## For Ev`, your recommendation
as it stands now, written whole (it replaces the earlier ones and is
the text that goes to Ev); `## For the orchestrator`, your answers to
1 to 3 with the code you read named, what moved you, and anything in
another reply you checked and found false.

A position is not better for being held by two of three. Change yours
only for an argument.
