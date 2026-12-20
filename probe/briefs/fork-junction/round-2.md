# Round 2: the junction margin

You are one of two designers on this question. Both first reports are beside this file, labelled `A.md` and `B.md`; yours is the one whose recommendation you wrote. Read both in full. `docs/prompts/designer.md` still binds you.

The two reports disagree on the final state:
- A: the door reads a value's validity as a three-outcome read, with each operation's domain condition read through the door from its operands, and the normal form opened to a value shown defined. A proposes an addition to E12.
- B: the door already reads invalid values on their expression (`Domain::Checked`). It declines here only at two opaque nodes minted by `anchor_step` (a place chosen at the box's midpoint), and with the place entering as a constant, 440 of 440 junction asks read Zero with nothing else changed.

Answer, each in your own words:
1. **The mechanism.** Two accounts of why the door declines: A's (first-order only under `Checked`; the normal form barred for invalid values) and B's (exactly two opaque leaves per ask, all minted by `anchor_step`). Can both be true at once? Which is the cause on this margin, and what would show it? If you can run something that decides it in under an hour (for example, the place as a literal with no other change, and then with A's change and the place left opaque), run it and report the counts.
2. **What this row needs.** Does B's measurement (junction asks all Zero with only the place as a constant) leave any part of A's design needed for this row? Is A's design needed elsewhere, independently of this row: the edges' carried sweeps, the 262 untraced `atan2` calls, the `Powi` near 1e180, `MarginDiag(Invalid)`'s two meanings?
3. **The place.** Is entering a chosen place as a constant sound? Weigh:
   - `anchor_step`'s comment ("so nothing re-values a reading at a place chosen at the nominal values");
   - DL5.2's place row ("it does not leave that operation");
   - Ev's choice (a) on PR 7852.

   What does the comment protect? If it protects something, what is the coherent final state?
4. **Ratified text.** Does either answer need E12 or DL5.2 changed? Which sentence, and is that this row's question or READREACH's (`an-invalid-value-the-door-reads-defined-and-straddling-is-undecided`)?
5. **What moved you**, and whether your own earlier argument has been answered. Say plainly if your recommendation is unchanged, and why.

Report as before, to the orchestrator with `send_message`, `## For Ev` first (unsigned; it names no model and no lane), then `## For the orchestrator`. At most 120 lines.
