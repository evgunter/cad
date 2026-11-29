DESIGNER REPORT, round 9: a-parted-path-with-no-turn-is-reported-as-an-empty-flip-crossing

## For Ev

**1. Forwarding, not a note (likely).** A certified leaf claims that its interval run encloses every point's run, so its measures are true over the whole leaf (E6). That holds only where every branch the run took is the branch each point takes. An undecided reading that chose a path breaks it. Points where the reading is definite may take the other branch, and the run proves nothing about them. So such a leaf is not proven even when its record equals the witness's.
- *The note's flaw:* certifying on an equal record leans on the record to show a difference, and an unlogged branch is exactly what the record cannot show. That risks a false certificate.
- *Forwarding's cost:* the leaves that certify today with an undecided unlogged reading inside bisect instead. That costs splits and then `Budget`, never a false certificate.
- *What the count decides:* not the rule, only the work. Every row that today's certified leaves trip must either earn an exemption (point 3) or stand as a latent unsound certificate, now caught.

**2. Until the door is repaired: ship them together.** If the gate must land first, a parted leaf bisects in the interim and turns terminal when the door forwards. A driver that cannot tell a decided leaf from an undecided one must not refuse it as decided. M19 measured that refusal losing a box that main certifies.

**3. A reading no box can decide:** a type at the site, argued in its ledger row and checked by measurement. There are two doors:
- *`unlogged`* forwards escalations.
- *A sound-either-way door* (the form of `k_stats::choose`) returns a pick or a tie, never an `Err`, so the caller has no undecided outcome to steer on. Its row must argue both of these:
  - (a) the caller's result is the same whichever branch it takes;
  - (b) nothing the record logs afterwards depends on which branch was taken.
- F23 fails (b): the set-aside ray changes which ray decisions are logged. So F23 forwards, which is what certifies M19's leaf.
- A tie that no box resolves and that does steer what is logged has no sound place behind either door. It is re-posed.
- Member replays (each certified leaf rebuilt at f64 at its corners and interior points) check the exemptions.

**Text for PR 7700's body and E6's diff:**
> "A leaf is decided when no reading taken over it came back undecided, logged or not. `k_stats::unlogged` drops a reading's verdicts and forwards its escalation, so an undecided leaf bisects (E6) before its record is compared. A reading may be taken without forwarding only through a door whose outcome cannot be undecided (a pick or a tie). Its ledger row argues that the caller's result and everything logged afterwards are the same whichever way it reads. A decided leaf whose record parts from the witness's with no decision turned is refused at once as `Parted`, naming the node and step: not proven either way, never a flip."

**What moved me:** nothing on the rule. Reading the third report sharpened why its note is unsound: the claim being certified is about every point's branch, not the record.

**Confidence.**
- Forwarding over the note: likely.
- The two-condition exemption: likely.
- "F23 fails (b)": sure, by M19a's logs.

## For the orchestrator

- **Want in the next measurement:** per ledger row, the certified leaves today that hold one of its undecided outcomes, and for each such leaf whether the member replays still equal the witness. Equal everywhere means the rows are candidates for exemption (a); any unequal one is a certificate already false today.
- Also wanted: `choose` ties per site, with whether anything logged follows the pick.
- **The unit:**
  - forwarding in `unlogged`;
  - `check_unlogged` callers whose `Err` steers either go to the forwarding path or are moved behind a pick-or-tie door with a row argument;
  - F23's text corrected;
  - `m19_tilted_cut` added as a row.
