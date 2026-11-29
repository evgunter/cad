DESIGNER REPORT, round 10: a-parted-path-with-no-turn-is-reported-as-an-empty-flip-crossing

## For Ev

**I move (likely): don't forward. An abandoned attempt is not the node's decision, and the record should hold a reader's answer, not its route.** The round-9 rule gives wrong answers on F23 and F41. It refuses the tour's certified leaves and the clearance drives, and every member replay of those leaves equals the witness (3,192 builds).

Terms:
- *Reader*: code that answers one question, such as which side of the body a point is on.
- *Sufficient readings*: methods the reader tries in turn, any one of which answers that question. Here they are the aimed rays, then the walk's volume verdict.
- *Route*: which attempt answered.

**1. Is the leaf decided? Yes.** "Could steer the build" means it could change what the node builds or answers.
- An attempt's undecided outcome only abandons that attempt. It belongs to the attempt, and the cast ladder already drops its whole log when the aim is set aside.
- The node's question was answered by a reading decided over the whole leaf: the walk's `Pass`, or a later aim's cast. The reader's contract ("another sign among the rays changes whether the side is read, never which side", `side_reader::SIDE`) makes that answer hold at every point, whichever method a point would use.
- So the leaf is decided when every question its build answers was answered by a definite reading.

**2. The tilted cut against the tour: the same build, recorded by route in one of them.**
- On the tour every aim is abandoned. The answer comes from the fallback and is logged once as `side_read`, so nothing of the route is on the record. The record is right.
- On the cut a later aim answers, and its own ray checks (`denom`…) are logged where the witness logged its first aim's checks (`advance`, `order`). The record holds the instrument's route, which the side reader's own doc says is not what it states. That is the wrong thing to record.
- Repair: every attempt's readings stay off the record, answered or abandoned, and the answer is recorded once as `side_read`. Then the cut certifies at 0.025, with no bisect.

**3. The four rows under the revised rule.**
- F23: abandons an attempt. Not forwarded. Right: the tour stays certified, and the cut certifies once the route is off the record.
- F31 inside a discarded cast: the attempt's, and dropped. F31's true tie: it picks one of two copies of one period mark, the same copy the witness takes, so it is equivalent in form and not forwarded. Right.
- F41: feeds an assertion's report (E10). Assertions are not in the certifying vector, so it is not forwarded, and the assertion reports itself as undecided. Right. Forwarding it bisected without end.
- F43: its `Err` fails the node, which already bisects (`Unsettled::Failed`). Right as today.

**4. My round-9 position does not stand.**
- Its soundness argument ("points may take the other branch") holds only where the other branch builds something else. Here the other branch is another sufficient method, which gives the same answer.
- What makes every point equal is the reader's contract, checked by the member replays, not the record.
- The note design gives right verdicts too, but by bisecting a decided leaf to make up for a record that logs the route.

**The sentences for PR 7700's body and E6's diff:**
> "A leaf is decided when every question its build answers is answered by a reading definite over the leaf. A reader that tries sufficient readings in turn records its answer once as a choice; its attempts, answered or abandoned, are not on the record, and an attempt abandoned on an undecided reading is the attempt's. A reading taken through the unlogged door may come back undecided only where its ledger row shows the outcome abandons a sufficient attempt, picks among equivalent forms, feeds a report, or fails the node. A reading that would choose between different builds is logged. A decided leaf whose record parts from the witness's with no decision turned is refused at once as `Parted`, naming the node and step: not proven either way, never a flip."

**Confidence.**
- Revised rule: likely.
- "The cut's record holds the route": sure (M19a's logs).
- "Every row falls in one of the four kinds": sure for the four measured rows, unsure for the rest until the sweep.

## For the orchestrator

- **What the runs still out decide:**
  - *Deep*: if the tour's certified mass collapses, as M20's narrowest-leaf counts predict, forwarding is refuted.
  - *Note*: if it certifies the cut at 0.0125 and changes nothing else, it is equivalent to this design on verdicts, and the choice is where the fault sits.
- **Add one run:** the cut with the answered aim's ray readings off the record. Expected: it certifies at 0.025, and its member replays equal the witness.
- **Unit:**
  - each ledger row states which of the four kinds its undecided outcome is;
  - the cast's readings go off the record;
  - F23's text is corrected;
  - the cut becomes a regression row.
