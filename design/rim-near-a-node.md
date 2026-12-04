# A rim near a node: what the union owes

## For Ev

**Recommendation (likely): keep your PR 5113 principle as written and make the code obey it. Do not
narrow it.**

Your principle says that a structural act that reads in band refuses "with the decision's own lever,
at the reading or at the result's finished-body gate". In this case the gate refuses, and that is a
legitimate place for it. Three things around the refusal are wrong:
- **How the boolean reports it.** At a door's gate, a finding that reads *in band*, or Zero with no
  act built for it, is the operands' ill-conditioning. It should be a typed refusal with the pose as
  its lever. That is what 5113's own description says: "`Escalated`, with the recourse 'tighten ε or
  move the geometry', never silently". Only a *definite* finding is a kernel defect
  (`ResultInvalid`).
  - Today every gate finding becomes `ResultInvalid`, whose standing is a blanket abort. That is why
    the test calls this a kernel fault.
- **How tier 3 reads the thin face.** It reads it four times too wide.
- **What tier 3 calls the refusal.** It mislabels it `HigherOrder`.

The refusal is owed per result. Only the three cells that keep the thin face refuse: `A ∪ B`, `B ∪ A`
and `B ∖ A`. `A ∩ B` and `A ∖ B` build.

**What the case is (sure; measured on main).**
- **The shape.** B is a unit rod whose cap stands `d` off A's axis. The cap's rim crosses A's wall
  twice, `2d` apart. Between the two crossings the rim bulges out past A's wall by `d²/2`.
- **The lune.** So a union keeps a **lune**: a face of B's cap between the rim arc and a straight
  line, which is where the cap's plane cuts A's wall. The lune is `d²/2` wide.
  - At each crossing, its two edges, a circle and a line (not two circles), leave the vertex almost
    along one ray. Tier 3 refuses that tie.
- **Where the band falls.** At ε = 10⁻⁹ and K·ε = 10⁻⁸, the crossings are decided apart from
  `d` ≈ 5·10⁻⁹. The lune stays within the band until `d = √(2Kε)` ≈ 1.4·10⁻⁴.
- **The brief's two refusals are one width, read either side of ε.**
  - At 15 zeros of the band the width reads Zero, and tier 3 calls it `HigherOrder`.
  - At 30 000 zeros it reads in band, and tier 3 calls it `InBand`.
  - `HigherOrder`'s sentence ("the two curve alike there") is false: their curvatures differ by 1.
    The width reads Zero only because the edge is short.
- **The over-read.** Tier 3 reads the parting at one vertex, as `½·κ·arm²` = `2d²`. But a lune closes
  again at its far end, so its true width is `d²/2`, a quarter of that.
  - So at `d` = 10⁻⁴ the union *passes* the gate, holding a lune 5·10⁻⁹ wide, which is inside the
    band.
- **What does not bear on it.** Neither PR 8208's coincidence ruling (two edges on *one* carrier) nor
  PR 8191.

**Provenance, corrected.** The clause was written on PR 5113 (decision 3), after you asked for a
general principle: "how do booleans decide these in band cases today? it seems like we need a general
principle". You ratified that PR.
- Both designers first misread the clause as agent text that went in passing.
- Weighed as ratified evidence, it settles where this refusal may sit. It is the code, not the clause,
  that departs.

**The final state:**
- **One reading of a span's height.** It reads how far a span of curve stands off a carrier, between
  two given points on the span, at the band.
  - Tier 3 reads a lune or lens (a face whose two edges meet at both ends) with it, in place of the
    per-vertex sagitta.
  - That is the 4× fix, and it also covers imports and `⊔` grafts.
- **`HigherOrder` splits.**
  - "The two sides stay within the band of each other over the shorter": the pose is the recourse, or
    `Unbuilt` where the reading is Zero.
  - "Curve alike": stays with the coincidence route.
- **The boolean routes its gate findings by class.**
  - In-band and Zero-unbuilt findings refuse typed, naming the operand cells that the lineage
    carries.
  - Definite findings stay `ResultInvalid`, a fault.
- **The row is re-pinned per operation.** From the crossings' band edge up to `√(2Kε)`:
  - `∪`, in both orders, and `B ∖ A` refuse typed;
  - `∩`, in both orders, and `A ∖ B` build at their closed forms.
  - "Alike in either operand order" still holds.

**The alternative: R, the run also read at construction (defensible; I lean against).**
- **What it is.** The boolean's crossing reading calls the same span-height reading on each run
  between two adjacent crossings. It refuses there, in the operations whose result keeps a cell the
  run decides.
- **Pros:**
  - it refuses before building;
  - it names the operands directly;
  - the crossing reading never answers "two transverse crossings" while the run between them is in
    band.
- **Cons:**
  - it is a second call site for a refusal the gate already makes correctly once the 4× fix is in;
  - nothing found breaks without it;
  - its one concrete gain, naming operand cells, the gate gets from lineage.
- **It needs no change to 5113.** "At the reading" already allows it.
  - Both designers had proposed narrowing the clause so that gate findings on a door's result are
    always faults. I withdraw that: it contradicts the principle you asked for, and nothing here needs
    it.
- **Reversible: yes, both ways.** R can be layered on top later, if refusing before building comes to
  matter.

**Confidences:**
- The geometry, the circle-and-line pair, the one width and the 4× over-read: **sure** (probed, and
  arithmetic).
- Per result over per pose: **likely**. `[coincidence.booleans]` states the obligation of the result:
  "its result holds no in-band pair".
- The gate, over the construction, as the home: **likely**, given 5113.
- That lineage can name operand cells in the typed refusal: **unsure**. Not traced.

## Rounds

- **Round 0.**
  - A put the refusal at the gate, typed.
  - B put it at the construction's crossing reading, and proposed narrowing 5113's clause so that gate
    findings on a door's result stay faults.
- **Round 1.** The designers crossed:
  - A conceded B's objections: the payload names keys of a discarded body; the in-band lune passes at
    1·√escalate; the construction's act goes unread.
  - B adopted per result, the `HigherOrder` split and the 4× fix.
  - A withdrew a false citation: `DeclarationRead::Moot` means "no declaration settles", not "moot for
    this operation".
- **Round 2.** Both converged on R over one shared span-height reading, per result. A answered B's
  "second reading" objection: one reading with two callers is what `[one-way.readings]` asks for.
- **Final.** The 5113 provenance makes the gate a site Ev ratified. Of B's objections to it:
  - the 4× fix answers the passing lune;
  - lineage answers the payload;
  - "the act goes unread" is exactly what "or at the gate" allows.

  So this report returns to the gate, with the 4× fix, and offers R as the alternative.

## For the orchestrator

- **Probe (not committed).** An environment-gated print in `tied_vertex_errors`, and a probe test of
  the one-cap pose over `k`, in zeros of the band:

  | `k` | Result |
  |---|---|
  | 7 | every cell escalates `VertexOnCurvedFace` |
  | 15, 40, 3000 | `HigherOrder` |
  | 30 000, 45 000, 60 000 | `InBand` (1.8e-9 at 30 000) |
  | 80 000, 1e5 | everything builds |

  `A ∩ B` and `A ∖ B` build throughout. The edges printed as a circle (`bend` 1) and a line.
- **The code departs from ratified text.** 5113's thread says a boolean's in-band gate finding is
  `Escalated` and a definite one is `ResultInvalid`.
  - The code wraps every gate finding in `ResultInvalid` (`boolean/ops.rs`, `boolean/material.rs`,
    `boolean/nary.rs`), and `BooleanError::refusal` gives it `Aborts`.
  - That is a row to file on its own.
- **Errors in the brief:**
  - "two circles" is wrong;
  - "parts past second order" is wrong;
  - 3000 zeros is red on main too.
- **Not measured:**
  - when the row went red (not bisected);
  - other poses, and other ε;
  - whether the gate's lineage can name operand cells.
- **Off-question row (P2).** The tie's 4× over-read lets an in-band lune finish. Witness: the one-cap
  pose at `d` = 10⁻⁴. It may join the lens row.
- **Position change.** This final reverses the round-2 agreement on R, on the provenance alone. Note
  it when reconciling with B.
