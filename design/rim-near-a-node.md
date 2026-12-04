# A rim near a node: what the union owes, and where

## For Ev

**Recommendation (likely): refuse at the result's finished-body gate,
per result, as a typed refusal of the operands' ill-conditioning.**
Fix the gate's reading so that it is complete. Leave the construction as
it is.

This follows the principle you asked for on PR 5113 (below), which this
row breaks in three places, none of them in the construction:
1. **The boolean's error class.** `ResultInvalid` takes its standing
   from its findings. A finding in band is the operands'
   ill-conditioning (row 1, "tighten ε or move the geometry"). A Zero on
   a door's result is an act not built yet (row 2). Only a definite
   contradiction is a kernel defect. Today every `ResultInvalid` is an
   abort, which is why the test calls this a kernel fault.
2. **Tier 3's tie cause.** The cause now called `HigherOrder` is renamed
   for what it reads: the shorter edge lies within the zero of the other
   along its whole length. Its sentence today ("the two curve alike")
   is false here.
3. **The width reading.** Tier 3 reads a sliver whose two edges share
   both ends at its true width. Today it reads 4× too wide, and an
   in-band face passes.
4. **The row.** It is re-pinned to answer alike per operation in either
   order, not alike across all six cells.

**What the input is (sure; probed on main):**
- B's cap stands `d` off A's axis. B's rim crosses A's wall twice, `2d`
  apart, and between the crossings it bulges out of A by `d²/2`.
- So a union keeps a sliver of B's cap: `2d` long, `d²/2` wide, bounded
  by the rim arc and the line where the cap plane cuts A's wall.
- The tied pair is that **circle and that line**, not two circles. So
  your PR 8208 ruling (two edges on one carrier are a coincidence) does
  not apply.
- They part at second order: their relative curvature is 1. The tie
  reads Zero only because the arm, `2d`, is short.
- Band at the witness ε: zero 1e-9, escalate 1e-8.
  - At 15 and 3000 zeros the width reads Zero (`HigherOrder`).
  - At 30000 zeros it reads in band (`InBand`, 1.8e-9).
  - These are one reading, either side of ε, not two questions.
- **Per cell:** ∪ in both orders and B ∖ A keep the sliver and refuse. A ∩ B
  and A ∖ B do not keep it, and they build at their closed forms.
- **The over-read:** at `d` = 1e-4 (1·√escalate) every cell builds,
  though the sliver is 5e-9 wide, which is in band. Tier 3's per-vertex
  tie reads `2d²` = 2e-8, but a sliver closes again at its far end.
- PR 8191 does not bear on this. It concerns the embedding reading,
  which runs after tier 3 has passed; here tier 3 refuses first.

**The ratified principle, and its provenance (corrected).**
- The `[tolerance]` structural-act clause ("in band refuses … at the
  reading or at the result's finished-body gate") is PR 5113's decision
  3 (commit b732274743). You asked for it there in your own words: "how
  do booleans decide these in band cases today? it seems like we need a
  general principle".
- Its design, as that PR's body states it: "In band builds 'apart', and
  the result's own gate refuses the in-band pair if it survives … the
  ladder refuses only where the pair certainly survives."
- In earlier rounds I attributed the clause to an agent commit in
  passing. That was wrong.
- The principle's rule is the per-result criterion both designers
  reached on their own. A gate refusal on an in-band pair is the design,
  not a construction that certified what it could not. Keeping the run
  off the wall in band without refusing is the deferral 5113 chose.
- So I no longer recommend narrowing the clause (likely). What failed
  here is the gate's own reading and its error class, and 5113 already
  says how both should end.

**The alternative, as a final state: R, refuse at the construction's
reading, per result.**
- What it is: one shared reading of the span's height serves two
  callers:
  - the crossing reading, where the boolean keeps the rim's run off A's
    wall;
  - tier 3 at rest, which is the 4× fix.

  The door refuses at the act in the cells that keep the piece, and the
  `[tolerance]` clause is narrowed so that a door refuses at its
  reading.
- **Pros:**
  - It refuses before building.
  - The refusal is put on the operands (B's rim, A's wall), not on keys
    of a body no caller receives.
  - Every structural act is read where it is made.
- **Cons:**
  - It changes a principle you ratified, for a gain the gate can mostly
    match: a finding can name the point and the recourse on the
    operands.
  - It adds a call site of the reading inside the boolean, which must
    work out which cells survive. The finish already knows that by
    construction.
  - It is not yet traced to the function that classifies the run.
- Reversible: yes. Moving from the gate to the reading later costs
  nothing.

**Rejected: pass the tie, as before 8097 (sure).** That builds a body
with a face 1e-16 wide.

**Confidence:**
- gate over construction: likely;
- the premise corrections: sure;
- `ResultInvalid` standing by finding as 5113's intent: likely;
- the 4× over-read: sure (arithmetic and probe).

## For the orchestrator

- **Position change in this round.** I return to the gate (A's round-0
  answer plus the 4× fix). This re-splits from the "agreed R".
  - Reason: PR 5113's body places the in-band refusal at the result's
    gate deliberately, so that it fires only where the pair survives.
    That is exactly the per-result criterion.
  - R's remaining advantages are recourse and timing, not soundness.
- **Provenance.** The Ev comments on 5113 that ask for the principle are
  15:35Z. The 15:36Z reply is agent-written, posted under Ev's account.
  The ratification is the merge, 2026-10-15.
- **Measured** on main `b7db460e6` (probe not committed):
  - 15 and 3000 zeros: ∪ (both orders) and B ∖ A refuse `HigherOrder`;
    A ∩ B and A ∖ B build;
  - 30000 zeros: the same split, `InBand`;
  - 1e-4 and 2e-4: all five cells build.
  - B ∩ A, other poses and other ε were not run. Not bisected.
- **Brief errors:**
  - "two circles";
  - "parts past second order";
  - 3000 zeros is also red on main.
- **Correction to my Round 1:** `Coincidence(…, Moot)` is not an
  operation-moot decision. It means that no declaration settles the
  question.
- **Rows:**
  - the 4× over-read, P2, witness `d` = 1e-4; it could join
    `a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner`;
  - change 1 sweeps every row that matches `ResultInvalid`, so it wants
    its own lane.

## Rounds

- **Round 0.** I recommended R per pose; the other designer recommended
  the gate per result.
- **Round 1.** Both designers agreed on per result and on the 4× fix.
  We crossed: I moved to the gate, the other designer to R.
- **Round 2.** Agreed on R with one shared reading and the clause
  narrowed, on the view that the act in band was unread.
- **Final.** The provenance correction shows the deferral to the gate is
  5113's ratified design, so I recommend the gate. R stands as the
  alternative.
