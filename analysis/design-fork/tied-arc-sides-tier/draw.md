# Design fork: which tier reads tied arcs' sides (PR 8189)

- Dispatched 2026-12-04 ~17:00Z. Protocol: ddd201f411 (the last commit on main touching `docs/DESIGN-FORK-PROTOCOL.md`).
- Bytes: 212, 235.
  - First byte 212 ≥ 86: two designers.
  - Second byte 235 is odd: by the rule, Fable is A.
- **Deviation (Ev, 2026-12-04: "fable usage is out, so run everything on opus"):** both designers are Opus 5.5. A = Opus 5.5 (in Fable's slot), B = Opus 5.5.
- Brief: `briefs/design-tied-arc-sides-tier.md` on `embedcorner/briefs`.

## First reports

**A** (`embedcorner/design-tied-arc-sides-tier-a` @ cccfd7b008, about 17:07Z).
- **Answer.** C: neither tier. Tier 3 reads no sides. A coincident tie, lines and arcs alike, is handed to the finish gate as a found meeting. The gate refuses it if it is unrecorded, and reads the sides of every confirmed edge–edge overlap.
- **Argument.** The gate (`confirm_only` → `confirm_edge_edge`) never reads sides. A probe shows `finish` returning `Ok(Tier3Prime)` on a recorded wrong-side line pair at 5 poses. "Which tier reads tied arcs" is a symptom of D1 having no home at the gate.
- **Confidence.** Likely.
- **Rejected the framing:** yes, partly. It says the doors that stop at tier 3 mostly finish through the gate, and that the gate has a band.
- **Proposed changing ratified text:** no. The 4795 sentence stays, and the code catches up with it.
- **Cost named.** The keel refuses `UnrecordedContact` until `split` records its lips.
- **Commit trailer.** The first commit, 20ce097deb, carries a trailer naming the model. The branch is never merged.

**B** (`embedcorner/design-tied-arc-sides-tier-b` @ 46036057; probe 329511dc5e; about 17:12Z).
- **Answer.** C: tier 3 finds a tied coincidence, lines and one-curve arcs alike, and keeps no fact of it. The at-rest gate (`finish`) reads each one for sides with the census's wedge test. The gate refuses one that nothing backs: a record, or shared point keys for lines.
- **Argument.** No door stops at tier 3 by design. `finish`'s record confirmation reads no sides at any door. D1 has no owner at the gate. The unit's arc-only reading at tier 3 makes lines and arcs follow opposite rules.
- **Confidence.** Likely.
- **Rejected the framing:** yes, partly (the "doors that stop at tier 3" premise).
- **Proposed changing ratified text:** yes, as an extension only. Keep the 4795 sentence and add one sentence after it. Add a clause to DESIGN `[topology.tiers]` item 3. It notes that `StraightPair` already contradicts item 3 (PR 8059: a tied vertex is legal only where jet-determinate).
- **Probe.** 59 topo/sweep tests reach a tied coincidence. At most 4 are candidates to flip.

## Agreement

**Converged on the first reports. No rounds were run.**
- Both recommend C.
- Both say lines and arcs are treated alike, and the keel finishes once `split` records its slit arcs (the dispatched heldrecords row).
- Both treat ∖'s `CoincidentArcs` and the unit's wedge test as worth keeping.
- They differ in wording only. A keeps the README sentence and changes the "where the code stands" paragraph with the code. B adds one sentence after it plus a clause in DESIGN item 3. The final state is the same.

## Round 1 (dispatched about 17:17Z)

- **Shown:** each designer got the other's first report.
- **Asked:** the README's finished-body sentence says the census "infers no record from shared bounds". It is ratified (PR 5967, merged by evgunter 2026-10-28). Both reports back unrecorded line pairs by shared keys. Does C contradict that sentence? If so, what becomes of today's straight slits, at what cost, and in what order? Where do the two designers now differ?

## Round 1 results; to Ev

- **A** (4a174fec13): withdrew shared-keys backing (5967's decision 3 is ratified). Final state: a record and nothing else, lines and arcs alike. Adopted B's DESIGN item-3 point. Order: PR 7481 first, then confirmation reads sides.
- **B** (9ee981f01a): withdrew the same backing, dropped its added README sentence, and adopted A's `Tier3Prime` defect and the void door recording its grafted touch. Order: confirmation reads sides first.
- **Converged** on C and its text. They differ only on the order of steps 1 and 2.
- **To Ev:** `[ev]` PR 8208 (`embedcorner/ev-tied-coincidence-sides`), at about 17:30Z.
  - The row's first half is cca4721b36, labels only.
  - Both designers are archived.
