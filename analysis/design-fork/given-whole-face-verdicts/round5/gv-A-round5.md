## For Ev

My round-4 report still says what I hold. This addendum settles the two remaining questions and signs the texts.

**Q1: the order of candidates for the kept record. Keep the existing preference, then written order (likely).**
- **Terms.**
  - *Admissible:* every face that would move onto a record reads Zero against it, over that face.
  - *The preference:* the one record that alone is also worn by a face the act leaves alone goes first.
- **(a) Peg glued into one segment of a two-segment bore. Both rules build in both orders.**
  - Written order alone, bore first: the bore's record is admissible and kept.
  - Written order alone, peg first: if the touched segment reads Zero against the peg's record, the peg's record is kept. That segment moves off the bore's record; the other segment stays.
  - With the preference: the bore's record (worn by the untouched segment) goes first and is kept in both orders.
  - So admissibility alone does serve the reason PR 6511 gave Ev for the key rule: nothing refuses in either order.
- **(b) Where the two rules differ.**
  - Both rules read the same candidates and refuse exactly when no candidate is admissible, so they never differ on build against refuse.
  - They differ only in which record is kept. The case is (a) with the peg listed first and the bore's two segments not joined by an edge.
  - Under written order alone, the bore ends on two records: the touched segment on the peg's carrier within ε, the other on the bore's own.
  - A coincidence that was structural (two segments of one surface) is replaced by one that nothing records, and a later operation sees two carriers. The preference keeps it structural wherever that is admissible.
  - That is what the preference buys. It is cheap: a census of keys per set.
- **(c) The order sentence in DESIGN `[operations.operators]`.** "The written order decides only which description a glued face keeps" limits what order may decide. It does not say order is the only thing that decides. Both rules satisfy it. Written order alone matches its letter more closely; the preference adds a rule that reads keys and no order.
- **(d) "Worn outside" before the fold.** It is defined there: the members' records and faces are in hand, and "outside" means a face of a member on that record that is not in the set.

**Q2: DESIGN `[coincidence.booleans]`'s parenthesis "(chosen by a fixed rule that reads keys, never values)".**
- **What you approved, and why.** You approved it on PR 6511 ("this looks good!", 2026-11-12). The reason you were given: the first-written rule built a peg glued into one segment of a two-segment bore in one operand order and refused it in the other. The rule for the README was "keep the record also worn by faces the verdict didn't read, otherwise the first-written operand's".
- **What would change.** "Never values" becomes "values only rule a description out".
- **Why the change is safe.** The order-dependence you were told about is now removed by admissibility itself (Q1 (a)). What "never values" protected is that a choice is never made by rounding between two descriptions in band of each other. That stays protected: values only exclude, and keys and order choose among the records that hold.
- **I amend the proposed wording to keep the preference:**
  > keeping one description for a merged face (the first, by a fixed rule that reads keys and then the written order, that holds every face moved onto it: values only rule a description out, and between two that hold the rule chooses)

**Texts.**
- **T1:** I sign the candidate as worded. Its closure clause is the edge closure, `[topo.one-record.token]`'s.
- **T2:** I sign the second variant ("the first record, in the kept rule's order, that holds every face of its set").
- **T3:** I sign the second variant, the preference kept.
- **T4 and T4b:** signed.
- **T5:** words signed, placed before the turn sentence.
- **T6:** as amended above.

**Confidence.**
- Keeping the preference: likely. The two rules never differ on build against refuse (sure), so this is a choice about structure, not about soundness.
- T6: likely.

## For the orchestrator

- **Q1.** I depart from the report that withdrew the preference. The withdrawal is right that admissibility serves PR 6511's stated reason. It misses that written order alone can split a record structurally worn by two faces. The test is the peg listed first, with the bore's segments not edge-joined.
- **Ev's choice on Q1.** If Ev prefers the letter of `[operations.operators]` over keeping structure, the first variants are the coherent alternative. Nothing else in the design changes with it.
- **PR 6511 thread, read-only.** Ev's comments are 2026-11-04 ("too detailed") and 2026-11-12 ("this looks good!"); the two in between are the orchestrator's. The kept-rule detail went to the README with the code, not to Ev.
- **Not run.** Nothing this round.
