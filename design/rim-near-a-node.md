# A rim near a node: what the union owes, and where

## For Ev

**Recommendation (likely, revised in Round 1): refuse at the
finished-body gate, typed and per result.** In this range, ∪ (both
orders) and B ∖ A refuse; A ∩ B and A ∖ B build. Four changes:
1. `ResultInvalid` takes its standing from its findings. It is a fault
   only where some finding is a defect.
2. Tier 3's `HigherOrder` cause is renamed for what it reads: the
   shorter edge lies within the zero of the other along its whole
   length. At a boolean's result that is a Zero the construction did not
   act on, which is unbuilt (row 2).
3. Tier 3 reads a two-ended sliver's true width, `d²/2`, not the
   per-vertex `2d²`. Today the over-read lets a result holding an
   in-band face pass.
4. The row is re-pinned: alike per operation in either order, not
   alike across all six.

My first answer (R below) put the refusal in the construction. I
withdraw it.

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
  change 3.
- **PR 8191 does not bear on this.** It is about the embedding reading,
  which runs after tier 3 has passed. Here tier 3 refuses first.

**Is `ResultInvalid { TiedVertexUnread }` a typed refusal or a kernel
fault?** It is typed once its standing comes from its findings (likely):
- `[coincidence.booleans]` asks that the result hold no in-band pair.
  `[tolerance]` lets an in-band decision refuse "at the reading or at
  the result's finished-body gate".
- `ResultInvalid`'s own doc says its findings mix readings in band with
  faults, and that "the first ladder that reads one splits it by cause".
- The construction never decided the sliver's width, so nothing it
  certified is contradicted.

**Ratified text:** none changed. I first proposed narrowing the
`[tolerance]` clause and withdraw that (Round 1).

**The answers, as final states.**
- **G, the gate, typed, per result (recommended, likely).** The four
  changes above.
  - The one reading of the sliver's width is tier 3's, which an
    imported body needs anyway.
  - Cells that do not keep the sliver build.
  - The refusal range runs to `√(2Kε)` ≈ 1.4e-4, so the row's 1·√escalate
    cells move from build to refuse.
  - What is left: the sliver is built and then refused (time only), and
    the findings name keys of a body the caller never holds; the
    sentence and recourse carry the meaning.
  - Reversible: yes.
- **R, the construction's crossing reading refuses per pose (withdrawn).**
  It refuses ∩ and A ∖ B on a decision that is moot for them, and it adds
  a second reading of the width the gate reads.
- **P, pass the tie as before 8097 (rejected, sure).** It builds a body
  with a face 1e-16 wide.
- **Acting on the Zero (collapsing the sliver) is not buildable today.**
  It would leave an edge that is off one of its faces' surfaces by up to
  the band, which is the Unbuilt of change 2.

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
- **Off-question defect to file (P2):** change 3, the width over-read.
  Witness: the one-cap pose at `d` = 1e-4. It could join
  `a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner`.
- **Sequencing:** change 1 touches every gate refusal and wants its own
  lane, with a sweep of the rows that match `ResultInvalid`.
- Not bisected (8097 is still the suspect).

## Round 1

**1. Criterion: per pose or per result?** Per result (likely).
- `[coincidence.booleans]` states the obligation of the result: "its
  result holds no in-band pair".
- `[tolerance]` ties a refusal to a structural act. For ∩ and A ∖ B, the
  run's height decides no act: line or arc as the cap's boundary gives
  the same body within ε. The kernel already names such a decision moot
  (`Coincidence(…, Moot)`).
- My "per pose" came from the reading being a pair outcome. A reading
  can belong to a pair and still be moot for some operations.

**2. Are A's objections to R met?** No, and both stand.
- Moot: as in 1.
- A second reading: `[one-way.readings]` forbids two readings of one
  fact. The sliver's width must be read at rest anyway, since an
  imported body can hold the same sliver, so tier 3 is its one reading
  and a reading at construction would be the second. The repair is to
  make tier 3's reading right (change 3), not to add another.

**3. Is my objection to the gate met?**
- "Certified, then not confirmed": met. The construction never decided
  the width, and `ResultInvalid`'s doc does anticipate splitting by
  cause. A is right (sure).
- "The gate passes the 1·√escalate body": met only by change 3, which
  A filed as unsure and off-question. I would make it part of the
  answer. Without it, the gate's typed refusal stops at `√(Kε/2)` and a
  body with an in-band face finishes.
- "Keys of a discarded body": not met, but minor. The finding's sentence
  and recourse ("move the cap") are what the caller acts on.

**4. Position.** Moved to A's (1), with change 3 made part of it, which
widens the row's refusal range to `√(2Kε)`. I would accept A's final
state with that amendment, and I believe A would: A's report already
predicts the same move if the over-read is confirmed.
