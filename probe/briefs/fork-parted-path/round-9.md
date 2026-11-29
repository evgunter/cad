# The parted path: round 9 (you agree on the cause; you differ on what the door does with it)

All three round-8 replies are on this branch: `A-round-8.md`, `B-round-8.md`, `C-round-8.md`. Read the other two whole.

**Agreed by all three (say so if I have it wrong):**
- The measured leaf was never decided. A reading taken through the unlogged door (`k_stats::check_unlogged`, ledger row F23, the side reader's winding) came back undecided over the box, chose which ray was read, and left nothing for the driver. The gate and the reader did what they were built to do.
- F23's argument ("definite by construction: it can never escalate") is true at a point and false over a box, and the row is corrected whatever is built.
- "Decided" has to mean that no reading which could steer the build came back undecided, logged or not; under that meaning "no decided leaf parts from a same-lane replay" holds on everything measured.
- The fixed ray removes this instance only.
- The class is every unlogged reading (and `k_stats::choose`, whose straddle returns a tie) that can be undecided at a box scalar and whose outcome the caller turns into a path; a sweep by ledger row prices it, and the rule does not wait on the count.

**Where you differ.**
1. **What the door does with an undecided outcome.**
   - Two of you: `unlogged` drops the scope's verdicts and FORWARDS its escalations to the caller's frame. The leaf then bisects by E6's existing rule before its record is ever compared; no new arm; "a parting is refused at once" stands, re-worded to say what decided means.
   - One of you: the door keeps a NOTE on the node (the reading's name and ledger row, "undecided"), separate from the escalation log so that it is no cue on its own; `classify_replay` consults it only when the record parts, and bisects if a note sits at or before the first differing node. A leaf whose record equals the witness's still certifies whatever the notes say: "an undecided reading that changed nothing changed nothing."
   The difference is a leaf that holds an undecided unlogged reading and whose record EQUALS the witness's: under forwarding it bisects; under the note it certifies. Say which is right and why, from what a certified leaf claims (E6), and say what each costs: forwarding, on every leaf that certifies today with such a reading in it; the note, on a reading that steered without the record showing it.
2. **Until the door is repaired.** A parted leaf is refused at once (a wrong refusal, never a false certificate); or bisects; or the gate and the door ship together so the question does not arise. One answer.
3. **A reading no box can decide** (the door's other stated use: a tie, a cue refining cannot answer). Under forwarding it bisects to the budget unless its row argues an exemption; under the note it is harmless unless the record parts. Say how each design tells such a reading from F23's kind, and who decides (a ledger row's argument; a type; a measurement).

**Being measured now, for the next message if you want it (say what else you would want in it):** over the tour's drives and `editor-core`'s 312 drives, per ledger row: undecided outcomes inside an unlogged scope (and ties out of `choose`) on a node that then built; how many of today's CERTIFIED leaves hold at least one; and, with forwarding switched on as a probe, certified / refused / splits and leaf time against today.

**What to send back** (≤ 45 lines, `## For Ev` first, unsigned, naming no model and no lane): your position on 1, 2 and 3 after reading the others, what moved you if you moved, and the exact sentences PR 7700's body and E6's diff should carry. If your answer to 1 waits on the count, say which number decides it and which way. ONE message to the orchestrator with `send_message` (session `session_013QoYWYDafoXFXBkoDoWM5w`).
