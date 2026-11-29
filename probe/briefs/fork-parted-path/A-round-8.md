DESIGNER REPORT, round 8: a-parted-path-with-no-turn-is-reported-as-an-empty-flip-crossing

## For Ev

**Recommendation (likely): the clause stands. The defect is at the unlogged door, and the unit repairs it there.**
- *The unlogged door* is `k_stats::unlogged` and `check_unlogged`. It is the way to take a reading without putting a verdict on the node's log.
- Today it also throws away the reading's escalation, meaning its "undecided over this box" outcome. It should keep the verdict off the log and pass the escalation on to the enclosing node.
- Then a leaf with any undecided reading that steers the build bisects before its record is ever compared. What is left to part is only the two lanes logging different work, and no split removes that.

**1. What this is evidence of (sure, read on `origin/main`).**
- `solid_contain::turned_inside` reads the ray's winding through `check_unlogged(…, "F23")`. Its `Err` becomes `RayFault::InBand`. `side_reader::aimed_ray` sets that ray aside and `cast_aims` tries the next aim. So the reading's undecided outcome chooses which ray is read.
- `unlogged` opens a scope and drops everything it recorded, escalations included. The driver's only cue to refine never reaches the leaf.
- Ledger row F23 justifies the door with "definite by construction… it can never escalate". That holds at f64. Over a box the turn's enclosure widens, and M19a measures it undecided.
- So the row's premise is false at the box scalar, and the door's own contract is broken: its doc admits a reading only where an escalation would be "a cue that refining cannot answer", and here a narrower box answers it.
- The gate is not at fault. It saw a different record and said so. The fault is that the record claimed "decided".
- The same shape on a *logged* in-band ray is already handled: the escalation stays on the log, so the leaf bisects even though the op built.

**2. Is this leaf decided? No.**
- "Decided" has to mean that every reading whose outcome steered the build was definite over the leaf, logged or not.
- The body's sentence "no decided leaf parts from a same-lane replay" is true under that meaning; this leaf is not decided.
- Today the code cannot tell, because an unlogged reading's `Err` leaves no trace. With the door forwarding escalations it can: `classify_replay`'s first step reads a node's escalations even when the node built, and bisects. That is exactly the switch M19a ran, reached by the existing rule rather than by a new arm.

**3. The clause: the exact sentences for PR 7700's body.**
> "A parting is refused at once, not bisected. Every reading that steers a build reaches the leaf's log, as a verdict or, where the reading is unlogged, as an escalation. So a leaf with any undecided reading bisects before its record is compared, and a fully decided leaf whose record parts is the two lanes logging different work, which no split removes. `k_stats::unlogged` keeps its readings off the verdict log and forwards their escalations."

- Diff: the E6 clause as already agreed. Add one line to the ledger's preamble: "an unlogged reading's escalation is the driver's, unless its row argues that no box decides it".
- The unit builds: in `unlogged`, splice the dropped scope's escalations into the caller's frame. Correct the F23 row. Add M19's tilted cut as a regression row: it certifies at ±0.05 with the form reading on.
- *Until that repair exists*, a parted leaf may be this shape. So ship the two together. If the gate has to land first, `Parted` bisects in the interim, and becomes terminal the day the door forwards.

**4. The class: what to sweep.**
- Two groups:
  - every `unlogged` and `check_unlogged` site, by its ledger row;
  - every `k_stats::choose`, whose straddle returns `Tie` without escalating and also steers.
- For each site, one question by reading: does the caller act on `Err` or `Tie` by taking another path, or only by refusing?
- One count by measurement, over the drives and the tour: escalations dropped inside an unlogged scope on a node that then built, grouped by ledger row.
- The answer to 3 does not depend on the count, because the door forwards by default. The count only decides which rows have to argue an exemption: a reading no box can decide, such as a tie.

**5. The fixed ray** removes this instance on this document only, by taking the moving body out of the ray. The door's defect is per site, so the answer stands.

**Confidence.**
- Recommendation: likely.
- The mechanism: sure, from reading `turned_inside`, `cast_aims`, `unlogged` and F23 on `origin/main`.
- "Forwarding reproduces M19a's certifications": likely, since M19a's switch bisects on the same node. Not run.
- "No other site is harmed by forwarding": unsure until the sweep. A row exempted wrongly costs splits and then `Budget`, never a false certificate.

## For the orchestrator

- **Rows:**
  - `unlogged` forwards escalations (P1, small).
  - Correct F23's "can never escalate".
  - The sweep in 4.
- **Not checked:** whether any ledger row's reading is one no box can decide and that is called often. If one is, forwarding costs that document's leaf budget until the row is exempted.
- **PR 7700:** take its body's clause off hold with the sentences above. The unit's scope grows by one door.
