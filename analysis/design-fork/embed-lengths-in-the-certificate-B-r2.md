## For Ev

**Unchanged:** no length in the certificate; the second-order reading and the pencil read the relative curvature's sign; the tie's arm leaves the certificate; the five-more sites read signs; the corner-vertex gap stays. Three things change.

**1. Retracted: "a sign is enough."** A strict sign of the relative curvature over a cell does not, by itself, bound how deep the faces may cross beside a tangent contact.
- At a tied vertex, main bounds the crossing over every cell by reading two things at the tie's arm: the slopes agree, and the bends part by more than the band.
- With only signs, a cell whose curvature enclosure is barely positive bounds nothing.
- At an edge's end, main bounds the crossing only at tier 3's stations, not over the cells between them.

**2. Added: the certificate reads one distance, the conceded crossing depth over the cell, and requires it to be within ε.**
- The depth is the zero's own offset from the separator, plus rate² ÷ (2 × relative curvature).
  - *Rate*: the first-order sine at which a face leaves the separator.
  - *Relative curvature*: how fast the two faces bend apart.
- It is a distance in metres, like the corner-vertex gap and the pencil's residual, so it is not a length gating the proof. No arm, run or width enters it.
- It decides something tier 3 never decided (how deep the crossing can be over this cell), and it decides none of tier 3's facts again.
- With it, the answer you were given on PR 8059 ("at most ε deep") is proved at every cell.
- Confidence: likely.

**3. Withdrawn: making tier 3 refuse a tie whose first-order angle is in the band.** The depth reading in 2 decides directly what you were promised, so tier 3 need not change. A tie with an in-band first-order angle passes wherever its conceded crossing is within ε.

**Numbers for "how deep can the conceded crossing be"** (ε = 1e-9 m, K = 10, band = K·ε):

| contact | main today | after this change |
|---|---|---|
| edge end, at tier 3's stations | ε/(4K) ≈ 0.025ε: tier 3 decides the first-order angle zero within ε, and the second-order sagitta past the band, at the same folded arm | within ε, read over every cell |
| edge end, between stations | no bound is proved (a defect on main) | within ε, read over every cell |
| tied vertex | ε/(4K), over every cell the certificate passes | within ε, read over every cell |
| lens node | ε, set by the pencil's residual decided within ε, whatever the curvature | ε, unchanged |

Tier 3's tie alone would allow K·ε/4 (2.5ε) at a tied vertex. Main does not concede that, because the certificate's slope check (`level`) refuses those ties.

**Changed text** (`[topology.tiers]`, the second-order sentence as PR 8521 leaves it). New wording:

"…the parting is read one order up: over each cell their relative curvature is of one sign, and the crossing that the first order leaves beside the contact is read over the cell as a distance and is no deeper than ε. That the two curvatures are apart is tier 3's end or tied vertex, read and not decided again; how far the faces part is asked by the distances above. Where no cell decides the sign or the depth, the question refuses naming the contact."

The recourse ("the relative curvature's reciprocal") stays with tier 3's refusal of an end or tie that is in the band, where `TieRefused` already names it.

## For the orchestrator

I re-read the tree for each point. Two errors in my first report are corrected below.
- **(a) The Facts doc.** "Tier 3 produces none today" refers to empty tie lists, not to ties. Ties do reach `tied_parted`, so the tie change can move bodies.
- **(b) "Sign alone is sound."** It is not; see 3.

**1. `level`: MOVE, to a fourth account.** What the code does:
- **Tier 3 (`tied_vertex::tied`):** keeps a tie unless the sine × the shorter extent is decided Positive. So a first-order angle in the band is kept. `read_tie` then decides the sagitta of the parting past the band at an arm bounded between the shorter edge's extent from below and its reach from above.
- **The certificate (`tied_parted`'s `level`):** requires (slope_y − slope_x) × arm to read Zero, i.e. within ε. The slopes are those of the sides `tied_side` finds lying on ψ, and its doc says those sides are not checked to be the tie's edges.
- **What `level` actually does:** it bounds the first-order term of the Taylor argument. With the sagitta over the cell's arms, it caps the crossing at ε/(4K) over the cell.

Against the three accounts:
- **A is false:** tier 3's fact gives only K·ε/4.
- **My B was true of the code,** but the remedy is wrong.
- **C's key-matching** guards which sides are read but bounds no depth.

**Final state:** `level` becomes Δslope² ÷ (2 × the least Δbend over the cell's arms), decided within ε. It needs no arm. It also refuses sides on ψ that leave at a real angle, which covers C's concern. Matching sides to `tie.edges` by key is harmless and optional.

**2. Depth: MOVE (the numbers are in the table above).**
- **Edge end at stations** (`dihedral::read_dihedral` → `wedge_of`, and `tangent_second_order`): Smooth requires sin θ × folded arm to read Zero, and the sagitta is decided past the band at the same folded arm, so depth ≤ ε/(4K). The `folded_lever_arm` doc says the three sites lever the same arm.
- **Edge end between stations:** `curving` takes the rate as zero from tier 3's End and reads no rate over the cell. `edge_wedge.rs` makes an end legal from its stations; `Bend::UnderDetermined` is still legal (row `a-wedge-end-is-legal-by-its-stations-not-certified-along-the-edge`). So main proves no depth there. **File it:** main does not prove the conceded depth at an end between stations. Ev was told "at most ε" without a qualifier.
- **Tie on main:** ε/(4K), from `level` plus the bends' sagitta over the cell's arms.
- **Lens:** a crossing point has Q_sep of the sign opposite to μ·P_e·P_f, so |Q_sep| ≤ |R|. With R/r decided Zero, the depth is ≤ ε whatever κ is. The κ sagitta only routes split or unread.

**3. Away from tier 3's reading: MOVE.**
- With a strict sign of κ over a cell and a rate that is zero only to the band, the proof is incomplete. The crossing sits at w ≤ 2|a| / κ_min with depth a² / (2κ_min), unbounded as κ_min → 0⁺. Tier 3's bound holds at its stations or its vertex only.
- **Owner:** the certificate, as the cell's concession: |h(0)| + a² / (2κ_min) ≤ ε, with a, κ and h(0) enclosed over the cell or its zero side.
- This decides something tier 3 never decided, and decides none of tier 3's facts again. It also closes the stations hole at each cell the certificate passes.
- **At a lens:** the residual R already does this, so nothing is added there.
- The measurement in flight should also count cells where the sign passes and this depth would not.

**4. Cusp: HOLD.**
- `injective::cusp` is called only when every class on the pair is `None` (tier 3 classed nothing). Its `Outcome::Cusp` becomes a split until `CUSP_DEPTH`, then refuses `SecondOrder` (`clearance.rs`). It never certifies, so it names a refusal and caps the depth.
- There is no End class to read where it fires, so "read tier 3's end" (A, C) cannot apply.
- **Final state:** "normals opposed" read as "the sum's enclosure contains zero", with no reach. Or drop it and let the floor refuse. I am indifferent between the two.

**5. The at-once refusal: MOVE to C's description, keeping my point about who owns the recourse.**
- **Today:** `curves_off` false → `EndRead::Undecided`, which splits unless the face is stuck. The question refuses at once only on `Never` (no extent or no carrier) or when stuck. "Refuses at once as ambiguous" describes tier 3 (`WedgeVerdict::InBand`, `TieRefused::InBand`).
- **Final state:** split while the sign or the depth is unresolved; refuse naming the contact where no carrier reads, the face is stuck, or the floor is reached.
- **Recourse:** it is tier 3's (`TieRefused` already names the curvature lever for the in-band case). The question's own `SecondOrder` refusal takes that family's text.
- Drop "never cut down to the walk's floor": `Undecided` can split there.

**6. Sentence of principle: owed.** Its substance:
- every rate the certificate reads over a cell is decided by its sign at its enclosure and held against no band;
- the band enters only as distances it concedes beside what the cells share (the corner-vertex gap, a carrier on ψ, the pencil residual, the crossing depth), each read over the cell and within ε;
- what tier 3 decided there it reads and does not decide again.

This is A's sentence plus "read over the cell, within ε". C's narrower sentence omits the concession.

**Not done:** I did not check `h(0)`'s exact form in `curving`/`side_on` for the depth sum, or whether `Zero` at `band.zero()` is exactly ε. Nothing was built or run.
