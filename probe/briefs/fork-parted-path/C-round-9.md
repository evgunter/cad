DESIGNER REPORT, round 9 (label C): what the door does with an undecided reading

## For Ev

**Recommendation (likely): I move to forwarding as the rule. The note survives only as what an exempted reading leaves behind.** Your agreed list is right.

**Terms.** *Unlogged door*: `k_stats::unlogged`, `check_unlogged` and `choose`, which take a reading and keep it off a node's record; each use cites an audit-ledger row. *Escalation*: a reading that came back undecided over the box, the driver's cue to split. *Forwarding*: the door drops the reading's verdict and passes its escalation to the node. *Note*: a separate mark on the node ("this unlogged reading was undecided") that is no cue by itself. *Exempt*: a ledger row argues that no box can decide the reading (an exact tie), so its escalation is not forwarded.

**1. The leaf with an undecided unlogged reading whose record equals the witness's: it bisects.** What moved me is E6's own first condition for a certificate: "every predicate definite". It does not say "every logged predicate". My round-8 sentence, "an undecided reading that changed nothing changed nothing", is true only if the record would show any change, and the record cannot be trusted to: the door exists precisely to keep things off it, on the strength of a ledger argument, and F23 is a ledger argument that was false. So the two designs err in opposite directions, as every earlier choice in this question did. Forwarding errs by splitting a leaf that would have been fine: it costs leaves and, at worst, budget. The note errs by certifying a leaf in which something undecided steered the build without the record showing it: a wrong certificate. I take the first, as before.

*What decides how far the rule goes, and which way.* One number from the measurement now running: how many of today's certified leaves hold at least one undecided unlogged reading or a tie out of `choose`. If it is near zero, forwarding is the whole design: no exemptions, no note. I expect it is not: the earlier measurement counted 15,307 readings on the tour and 12,215 in the corpus undecided at the least band (`period_near_mark`), on documents that certify. Those are ties no box decides, and forwarding them would send every such leaf to the budget. Then some rows must be exempt, and question 3 becomes the design.

**3. A reading no box can decide.** Forwarding alone tells it from F23's kind only by a ledger row's argument, and a wrong argument puts the row back where F23 is today: silent. The note alone needs no argument, at the price in 1. So: **forwarding is the default, and an exempt row leaves a note in place of the escalation it withholds.** A leaf that parts with a note at or before the first differing node is undecided and bisects; a leaf that parts with none is `Parted`, refused at once. A wrong exemption then costs what my round-8 design cost everywhere, on that row only, and it is never silent. Who decides an exemption: the ledger row argues it (the margin is a difference of two readings of one quantity, undecided at zero width too), and the measurement checks it (an exempt row's reading must be undecided on the zero-width replay of the witness as well; a row undecided over a box and definite at zero width is F23's kind and is not exempt).

**2. Until the door is repaired: the gate and the door ship together.** One unit. If they must be separated, the gate waits; I would not ship either interim.

**The sentences for PR 7700's body and E6's diff:**

> A leaf is decided when no reading taken over it came back undecided, logged or not. The unlogged door keeps a reading's verdict off the record and forwards its escalation, so a leaf holding an undecided reading bisects before its record is compared (E6). A ledger row may exempt a reading that no box can decide; such a reading leaves a note in place of its escalation. A leaf whose record parts from the witness's with no decision turned is undecided, and bisects, if a note sits at or before the first node that differs; otherwise it is refused at once as `Parted`, naming the node and step: not proven either way, never a flip.

If the count is near zero, the third sentence and the first half of the fourth go, and the rest stands.

**Confidence.** Forwarding as the default: likely. That exemptions will be needed: likely, on the least-band counts already measured. The note as the exemption's form: likely; it is the only part of my round-8 design I keep.

## For the orchestrator

- **I agree with the other two on the default**, and add one thing to it: an exemption is never silence. Their designs differ from mine now only for exempt rows.
- **What I would want in the next measurement message**, beyond what you list: per ledger row, whether its undecided outcomes also occur on the zero-width replay of the witness (the test that separates a tie from F23's kind); and under the forwarding probe, how much of today's certified MASS survives, not only leaf counts, with `period_near_mark` and any other least-band row broken out.
- **`choose` needs its own line in the unit:** it returns a tie and no escalation exists to forward. Either it mints one (default) or its row is exempt and it leaves the note.
- **Read this round:** only the two round-8 replies; nothing in the tree beyond what I read in round 8; nothing run. The 15,307 and 12,215 figures are from the M19 summary's least-band item, and I am inferring that those readings pass through an unlogged door; the per-row table will confirm or refute it.
