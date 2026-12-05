## For Ev

**1. `Parted`: I move to row 4, `unreachable!`, landing once its causes are closed; a typed refusal until then (likely).** What moved me is the taxonomy's own text. "Rows 4 and 5 split on re-derivation, not on cost"; `unreachable!` is "for a state the current best understanding says only a kernel bug reaches, however many interacting parts that understanding rests on" (Ev, PR 4006). Row 5 is a check *added* to re-derive an invariant, whose absence changes nothing shipped. The drive's comparison is not added. It is the gate itself: a branch the code must take to certify or refuse. A parting is observed in that branch. So the taxonomy says row 4, and it excludes cost as a reason, which answers my round-11 argument that a panic loses the whole study.
- **Final state:** a parting panics in release, debug and CI alike, naming the node and step and saying the leaf's replay and the witness logged different work there.
- **Until the causes are closed:** the typed `Parted` ships, refused at once, never a flip. That holds until the parity row is green, every reader that tries alternatives goes through the one door, and cause 3 is settled (point 2).
- **Before row 4 applies,** "only a kernel bug reaches it" must be the current best understanding, not a position.

**2. The third cause (a box-overlap test handing on a pair the other run prunes) is a defect in my final state (likely).** It puts a route on the record: which pairs were examined, and a pair examined and found apart builds nothing. That breaks the rule all three of us hold, that the record holds answers, not routes.
- **What removes it:** the pair walk becomes a reader through the same door. A pair it examines and finds apart is an attempt that answered "nothing here", and leaves no step. Only pairs that meet put their decisions on the record.
- **If the measurement finds a decided leaf parting this way on today's build:** it is reachable by input now, so `Parted` stays typed (row 1) until the walk is converted, and only then goes to row 4.
- **If no decided leaf parts:** nothing changes, and the walk still converts before row 4, since it is a known route-on-record.

**3. The four exempt kinds go in the ledger's preamble, not in E6.** E6 states the principle; the ledger states its rows. The one text for PR 7700's body and E6's diff:
> "A leaf is decided when every question its build asked was answered by a reading definite over the leaf, logged or not. A reader that tries sufficient readings in turn owns its attempts: an attempt, abandoned or answering, leaves no step and no escalation on the node, and the reader records its answer once. An escalation on a node's log means a question ended unanswered, and the leaf bisects (E6). An assertion's undecided bound is the assertion's report (E10). A decided leaf whose record parts from the witness's with no decision turned is a kernel defect: until lane parity is tested and every reader of this kind goes through the one door, it is refused at once as `Parted`, naming the node and step, never a flip; thereafter it is `unreachable!` naming them (`[failure.taxonomy]` row 4)."

**Confidence.**
- Row 4 by the taxonomy's text: likely.
- Cause 3 is a route defect: likely; it is unmeasured whether today's build reaches it.

## For the orchestrator

- **Provenance:** the "(Ev, PR 4006)" in the rows 4/5 paragraph marks Ev's own ruling. `git log -S` in this shallow checkout shows only the PR 7048 graft.
- **Sequencing:** the conversion from typed `Parted` to `unreachable!` is its own small row, `blocked_on` the parity row, the reader sweep and the pair-walk conversion.
