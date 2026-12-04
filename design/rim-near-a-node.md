# A rim near a node: what the union owes, and where

## For Ev

**Recommendation (likely, after Round 2): the door reads the run at
the act and refuses per result, through one function tier 3 also
calls.**
- **The function.** One function reads the width of a two-ended sliver:
  two curve runs that share both ends, `d²/2` here. It is the one reading
  of that fact.
- **The door.** Where the boolean keeps the rim's run off A's wall, it
  calls that function on the rim arc and the line it is about to mint:
  - definite keeps the run;
  - in band refuses with the pose as lever;
  - Zero refuses Unbuilt (row 2).

  It refuses only in the cells whose operation keeps that piece: ∪ in
  both orders and B ∖ A. A ∩ B and A ∖ B build.
- **Tier 3.** It calls the same function at rest, for imported bodies and
  as the backstop. That fixes today's 4× over-read.
- **`HigherOrder`.** It splits into "curve alike" and "within the zero
  along the whole shorter edge".
- **`[tolerance]`.** Its clause narrows for doors: a door refuses at the
  reading. A gate finding on a door's result is a fault.
- **The row.** It is re-pinned per operation, alike in either order.

**The premise, corrected (sure; probed on main in `settle`):**
- **It is a circle and a line, not two circles.** At 15 zeros
  (`d` = 1.5e-8; band zero 1e-9, escalate 1e-8), every refused tie
  pairs B's rim circle with the line where B's cap plane cuts A's wall.
  So Ev's ruling on PR 8208 does not apply: the two edges are on
  different carriers.
- **They part at second order.** Their relative curvature is 1. The
  parting reads Zero only because the arm, the line's length `2d`, is
  short: the sagitta `2d²` is 4.5e-16. `HigherOrder`'s sentence ("curve
  alike there") and its recourse are both false here.
- **The two refusals are one question.** The tied edges bound one face:
  the piece of B's cap outside A, a sliver `d²/2` wide between the rim
  arc and the line. The band reads it Zero at 15 and 3000 zeros
  (`HigherOrder`) and in band at 30000 (`InBand`, 1.8e-9). Only the
  verdict on one width changes.
- **What each cell keeps decides its answer.** ∪ in both orders and
  B ∖ A keep the sliver and refuse. A ∩ B and A ∖ B do not keep it, and
  they build.
- **The gate misses part of the range.** At `d` = 1e-4 (1·√escalate),
  every cell builds. The sliver is 5e-9 wide, in band, but the
  per-vertex tie reads `2d²` = 2e-8 and decides it. A sliver closes
  again at its far end, so the tie over-reads its width by 4. That is
  folded into the shared function.
- **PR 8191 does not bear on this.** It is about the embedding reading,
  which runs after tier 3 has passed. Here tier 3 refuses first.

**Is `ResultInvalid { TiedVertexUnread }` a typed refusal or a kernel
fault? Here, a fault the gate caught (likely).** The door kept the run
off the wall without reading it. `ResultInvalid`'s doc anticipates
splitting its findings by cause, which suits bodies at rest. For a
door's result the reading is owed at the act.

**Ratified text:** narrow the `[tolerance]` clause "at the reading or at
the result's finished-body gate" so that a door refuses at the reading.
That clause is agent-written (commit 674f746ed).

**The answers, as final states.**
- **R′ (recommended, likely):** the recommendation above.
  - The door makes no unread act, and its refusal is put to the user on
    the operands.
  - One reading, two callers.
  - Reversible.
- **G (the gate alone, typed per result, with the 4× fix):**
  defensible.
  - It leaves the door making an unread act.
  - Its refusal names keys of a body no caller holds.
  - It needs `ResultInvalid` to take its standing from its findings.
- **P (pass the tie, as before 8097):** rejected (sure). It builds a
  face 1e-16 wide.
- **Acting on the Zero (collapsing the sliver)** is not buildable today:
  it leaves an edge off one of its surfaces by up to the band.

## For the orchestrator

- **Measured** on main `b7db460e6` (dev build, witness ε; probe not
  committed):
  - 15 and 3000 zeros: ∪ (both orders) and B ∖ A refuse `HigherOrder`;
    A ∩ B and A ∖ B build;
  - 30000 zeros: the same split, `InBand`;
  - 1e-4 and 2e-4: all five cells build.
  - B ∩ A, the other poses and other ε were not run.
- **Brief errors:** "two circles"; "parts past second order". 3000 zeros
  is also red on main.
- **Off-question defect to file (P2):** the width over-read, unless R′ lands first.
  Witness: the one-cap pose at `d` = 1e-4. It could join
  `a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner`.
- **Sequencing:** change 1 touches every gate refusal and wants its own
  lane, with a sweep of the rows that match `ResultInvalid`.
- Not bisected (8097 is still the suspect).

## Round 1 (summary)

- **Moved to per result:** `[coincidence.booleans]` states its
  obligation of the result, and the run's height decides nothing ∩ or
  A ∖ B keeps.
- **Two objections to R:**
  - "a second reading of the width" (`[one-way.readings]`);
  - "R refuses moot cells".
- **Then:** moved to G, with the 4× fix made part of it.
- **Correction:** I cited `Coincidence(…, Moot)` as an operation-moot
  decision. It is not one (A's round 1): it means no declaration
  settles the question. The per-result argument stands without it.

## Round 2

**1. Does `[one-way.readings]` answer A's argument? No (likely).**
- That rule forbids two predicates for one fact. It does not forbid
  making an act without reading it.
- Keeping the rim's run off A's wall is a structural act. It decides
  which cells the result has. `[tolerance]` says "Zero acts …, in band
  refuses" for every such act, and the door makes this one unread.
- Tier 3 reading the result afterwards does not read the act. It reads
  a body the caller never gets, with keys and a lever the caller cannot
  use (A conceded this).
- So the reading is owed at the act, whatever tier 3 does.

**2. Does a per-result refusal at the reading remove my moot
objection? Yes.**
- The door knows which side the piece lies on (OUT of A) and which
  cells its operation keeps.
- So R refuses ∪ in both orders and B ∖ A only, and ∩ and A ∖ B build.

**3. A final state that gives both: yes, R′.**
- One function reads the width of two curve runs that share both ends.
  The door calls it on the rim arc and the line it would mint; tier 3
  calls it on two edges of one face at rest.
- `[one-way.readings]` asks for "one reading, which every consumer
  reads". That is two consumers of one reading, not two readings.
- The function also replaces tier 3's per-vertex `2d²` with the true
  `d²/2`, so the 4× fix and the door's reading are one change.
- Caveat (unsure): at construction, the door's pair is a curve and the
  section it is about to mint, before that section is an edge. If the
  section is not in hand at the act, the function takes the curve
  against the surface's section line. The function must then be stated
  over carriers and spans, not over edges, so that both callers fit.

**4. Position.**
- I am back at R, per result, as R′.
- I adopt `[tolerance]`'s narrowing for doors, which I withdrew in
  Round 1.
- With per result agreed, I see no fork left for Ev beyond ratifying
  the `[tolerance]` change, which is agent-written text (674f746ed).
