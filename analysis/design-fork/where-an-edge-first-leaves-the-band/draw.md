# Draw: where-an-edge-first-leaves-the-band

- Date: 2026-12-20 (drawn at 02:48Z, at dispatch).
- Protocol: `9269d104df` (`docs/DESIGN-FORK-PROTOCOL.md`, last touched on main).
- Bytes (`/dev/urandom`, in order): 167, 129.
- First byte 167 is not below 86: two designers.
- Second byte 129 is odd: **Fable is A, Opus is B.**
- Models as dispatched: A = Fable 5.2 (Agent tool, model `fable`), B = Opus 5.5 (Agent tool, model `opus`).
- Program: EMBED. The unit `the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band` (P1) stopped on its measure-first item 2 (lane session `session_018u3gVHLGmVCQ6p8Y1P8inq`, 2026-12-20 02:46Z). The problem statement is `problem.md`. The lane's candidate readings are withheld from the designers, per the protocol.
- Dispatched at 02:49Z as background agents of the orchestrator's session, each with a private copy of `problem.md`.
- A's first report delivered at 02:56Z (`round-1/A.md`; harness: 148,699 tokens, 16 tool uses, 444 s; nothing run).
- B's first report delivered at 03:03Z (`round-1/B.md`; harness: 196,288 tokens, 24 tool uses, 879 s; nothing run).

## First reports (recorded 2026-12-20, before any reconciliation)

Each: answer; one line of argument; confidence; whether it rejected the framing; whether it proposed changing ratified text.

- **A.**
  - *Answer:* stop asking where the edge leaves the band. Read the edge as a head from each shared end and a rest. Every point of a head is within the band decided within ε (today's means: its greatest distance at most K·ε + ε, bounded from above by points decided on the face). The rest is more than the band, asked as a part is. An edge with no rest refuses. Nothing locates the cut.
  - *Argument:* a threshold crossing is certified between two levels, and the model's precision (`[tolerance.measure]`, ε) is the least gap. Every body valid under the clause has such a cut, and every body certified this way is valid after a displacement of at most ε. The clause already concedes "within ε … beside what the cells share".
  - *Confidence:* likely; cost unsure.
  - *Rejected the framing:* yes ("where it first leaves" is a level set no enclosure decides, and is not a fact of the body).
  - *Ratified text:* replaces the second distance's bullet, and adds a line on the head's reading to "How those distances are read".
- **B.**
  - *Answer:* keep the clause's meaning, and read the leave by a sign. From each shared end the reading goes within the band (upper bound), then rising over a piece holding the leave (a sign: tangent against the face's normals, or against directions from its boundary), then past (lower bound). No reading is decided at the band.
  - *Refuses:* a return into the band, an edge that never leaves, and an edge whose distance stands still or peaks exactly at the band. The last is an in-band refusal.
  - *Argument:* bounds alone can never certify the piece holding the leave, so shape information (a sign) is needed. A sign keeps the verdict a fact of the faces, with no new threshold.
  - *Confidence:* likely; the sign's means and cost unsure.
  - *Rejected the framing:* in part. As written, "a rest is asked its least distance" refuses every such edge (the infimum at the leave is the band), so the fault is that one sentence.
  - *Ratified text:* re-words the second distance; narrows "nothing asks where on the face the least is attained"; adds a paragraph on reading the leave by a sign.
  - *Rejects* two-level hysteresis: a threshold above the band is a third dial beside ε and K, and must sit well above ε.

**Agreement on the final state.** Both agree on:
- the premise: no bound reading decides the piece holding the leave;
- that the edge is within the band beside its shared ends and nowhere else;
- the refusal of returns and of an edge that never leaves;
- a new reading of every point of a piece within the band, from above;
- not asking a length.

They differ on (1) how the hand-over between head and rest is certified: two levels ε apart (A), or a rising sign over a piece (B); and (2) what follows from it:
- A certifies a sub-ε wobble above the band that B refuses;
- B refuses a stationary or peaked distance exactly at the band, which A certifies when it is within ε;
- B adds a shape reading (normals or boundary directions) that A avoids;
- B judges A's ε gap a new dial, while A takes ε as the model's own precision.

Not agreed; round 2 runs.

## Round 2 (dispatched at 03:04Z)

Both designers were resumed with the same message but for the label and the path. Each got a private copy of the other's first report, whole, plus where the two meet and six differences:
1. how the hand-over is certified;
2. what each certifies that the other refuses;
3. whether ε is the model's precision or a new dial;
4. whether a sign is feasible and what it costs;
5. the premise that the literal text refuses every such edge;
6. the DESIGN text.

The ask: what moved, whether its own argument is answered, a whole final state with text, and, if still apart, the split as a decision. Measurement on the crate is allowed, read only.
- Round 2, A delivered at 03:05Z (`round-2/A.md`; harness: 160,700 tokens in total, 17 tool uses in total, 77 s for the round; nothing run).
  - *Held:* two levels as the means.
  - *Took from B:* the premise (today's text, read literally, refuses every such edge), the null-edge sentence and B's top-sentence wording.
  - *Withdrew:* its arguments against the sign at kinks and at a tangential leave, and its claim about the tongue's slope (a plane is exact). It keeps one: a shallow leave over a curved face, where the sign likely does not resolve.
  - *Stated* the split as a decision, and named a measurement that would settle it.
- Round 2, B delivered at 03:05Z (`round-2/B.md`; harness: 210,520 tokens in total, 25 tool uses in total, about 128 s for the round; nothing run). **Moved to A's final state**: two levels ε apart, by values only; the sign dropped.
  - *Why:* a gap of exactly ε is the model's precision (`[tolerance.measure]`), and the certified-pair sentence already reads ε and the band together, so it is not a new dial. What the sign adds is a distinction finer than ε.
  - *Final state:* simpler. The PR 8452 sentence "nothing asks where on the face the least is attained" stands.
  - *Kept:* the premise, the null edge, and the stall stop, now owed by this unit.

**After round 2: agreed.** Both recommend the same final state:
- **Head:** every point within the band of the other face, to the model's precision. Today's means: its greatest distance is at most K·ε + ε, from above by points decided on the face.
- **Rest:** more than the band, asked as a part is.
- **The cut:** not located and not kept.
- **Refusals:** an edge with no rest refuses, and an edge of no extent is asked nothing.
- **Text:** the second distance's bullet is replaced, and a line on the head's reading is added to "How those distances are read". The other sentences stand.

The wording differs only in the bullet's title and phrasing. Both name the same open cost risks, for the lane to measure: placement near the other face's trim at its certified error, and a shallow leave from a curved face. Reconciliation ends with an agreed recommendation.

**Off the question (both):**
- a face's interior bowing into the band of the other face away from what they share may be read by nothing (unverified; one fixture);
- the same edge-against-face reading runs once per face pair holding the edge (cost only);
- the stall stop becomes owed once every rest starts within ε of the band.

Times in this file are from the orchestrator session's transcript (corrected 03:11Z; the first entries carried estimates).

## Round 3 (reopened after Ev was asked, before Ev answered)

- 04:31Z: the lane building the agreed answer reported it not feasible with today's head reading (`embed/rest-of-an-edge` @`e91c693c62`): near the other face's trim the head's bound from above overshoots by about 1/sin, so valid bodies (the neck at 100 bands, a slotted pyramid) are refused; rests cost up to about 600× the walk. `[ev]` was taken off PR 9619 (comment 7880544136).
- Round 3 sent at 04:3xZ to both designers, identical text (`round-3/brief.md`): the lane's numbers, condensed; asked whether the principle or only the means changes, and whether cost bears on the choice.
- B (04:4xZ; harness 227,005 tokens total, 6 tool uses, 87 s): **holds two levels.** The overshoot is placement's margin: `cell_region_lifted` decides at the band in both steps, the defect PR 8521's item 1 diagnosed and Ev approved mending (placement at the trim's certified error), not yet built. With that mend a decided point lies within √(band·ε) of the foot, which bounds the overshoot to about ε/2, on curved faces and trims too. The `[ev]` text needs no change; the body should name the dependency. The cost was measured without the mend, so it measures neither final state; re-measure after it.
- A (04:4xZ; harness 170,585 tokens total, 0 tool uses, 94 s): **moves to the sign** (B's round-1 hand-over): within the band from above by any decided point, then a stretch on which the distance is shown rising, then the rest past the band. Bounds-only hand-over fails at any gap (the overshoot is a ratio); a flush cell is not general for curved trims. Cost bears on the choice: two levels start every rest within ε of the band by construction, the sign lets a rest start at about two bands. The `[ev]` text must change.
- The designers crossed: positions moved but did not meet.
- Round 4 sent at 04:36Z to both, identical questions (`round-4/brief.md`), each with the other's round-3 report in full.
- A (04:38Z; harness 179,687 tokens total, 0 tool uses, 69 s): **back to two levels**, withdrawing its round-3 move: the overshoot is second order in the decided point's offset from the foot (δ²/2d), so with the placement mend a ball around the foot suffices for any trim; generality no longer argues for the sign; the 600× measured the open fringe window. One exposure survives: a trim whose certified error is a sizeable part of ε narrows the rest's ε/2 of room from below (a loose-trim fixture settles it; remedy within two levels: the level beside the trim's own error). Conditional on the lane's re-run with the mend.
- B (04:38Z; harness 237,828 tokens total, 0 tool uses, 72 s): **holds two levels**, unmoved; the inherent cost difference is a log factor; the sign also needs the mend (surface past the trim makes its surface distance fall). The text should not change until the mend's measurement is in.
- **Agreed after round 4**: two levels, the `[ev]` text as sent; the placement mend (PR 8521 item 1) is owed under either answer and comes first. Both name the measurement that would move them (the lane's switch table, a loose-trim fixture, rest time at band + ε/2 against two bands, head time near the cut, the sign with and without the mend).

## The measurement both made their round-4 agreement conditional on

- 05:22Z: the lane re-ran with a test-only switch that makes both placement steps decide at ε/2 and ε (ε standing in for the trim's certified error; no fixture edge carries one). Its report is `embed/rest-of-an-edge` @`68fde6ed2d`. Sectors were off.
  - **A valid rest still InBand: none.** The pyramid's head ratio went from 0.7071 to 1.0000. The pinch at 0.5 bands is still refused.
  - **Rest time** starting at band + ε/2 against two bands: 1.0× and 3.3× (Interval 1.0×, 2.3×).
  - **Fringe cuts:** about 98% of today's cuts were fringe; the mend closes that window.
  - **The neck failure was the lane's own head bug** (chord projection on a curved boundary arc), fixed by a Gauss-Newton foot. The lane retracted its claim that curved faces need a new region arm.
  - **Pyramid s=1e-6:** 4 rests end at RUN_CUTS. All 4 clear from two bands; they are stalls.
  - **Not done:** the loose-trim fixture, the EMBEDCORNER witnesses.
- Round 5 (a confirmation; the report sent to both, `/round-5` not kept as a brief because it is the lane's report verbatim):
  - B (05:3xZ; harness 239,596 tokens total, 0 tool uses, 5 s): **holds.** Cost is under its 5× bound and does not decide for the sign. The stall stop is still owed. The loose-trim fixture and the EMBEDCORNER witnesses could reopen the fork if either refuses a valid rest. The mend lands as its own unit first.
  - A (05:3xZ; harness 181,995 tokens total, 0 tool uses, 11 s): **holds, with one condition unmet.** It had asked for no rest ending at the budget on a valid body, and 4 do. If the reading's own means (a tighter enclosure, or the budget) cannot clear them and the sign reads positive on them, that is the sign's case. It asks for the sign check on exactly those 4, and for the loose-trim fixture and the witnesses, before feasibility is claimed.
- **Agreed after round 5:** two levels, the `[ev]` text as sent. The open exposures are the loose-trim fixture (now in the placement mend unit), the 4 budget rests (the sign check and the stall stop, on rest-of-an-edge), and the EMBEDCORNER witnesses.

## Ev's answer

- 2026-12-20 06:55Z, on PR 9619: "sounds good!" That approves two levels, the text as sent. The labels are A = Fable 5.2 and B = Opus 5.5 (bytes 167, 129), recorded on the fork-log row.
