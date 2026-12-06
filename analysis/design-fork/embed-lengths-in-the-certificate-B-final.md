**1. The six points.** I agree with all six.
- On point 6, a correction to my own round-2 report: a defect at an edge's end with K·ε/4 depth is not there. Tier 3's first-order test at an end decides Zero, within ε, at the same folded arm as its second-order test, so the end's bound at its stations is ε/(4K), as the point says.
- The tie change does move bodies. `tied_side`'s doc names the boss over a hole as reaching a tied vertex. My round-1 note that it moves none was a misreading.

**2. (T1).** Signed. Wording preferences: indifferent.

**3. [REFUSE]: R1.** R2 promises that a contact is "never cut down to the walk's floor", and the reading it describes does not deliver that. R2 refuses at once only when the curvature at one point of the contact in the cell is not one sign. Where the curvature crosses zero elsewhere on the contact (between tier 3's stations, or at a lens), the cells beside that zero still split until the walk stops. DESIGN text should not promise what the code does not do. R1 describes what the code does, and still names the contact and the recourse. If the budget matters, a point read can be added under R1 as an optimisation without changing the text.

**4. [DEPTH]: D1.** The shared edge's own offset of up to ε is tier 3's residual (`[tolerance.residuals]`: every derived cache within ε of its description). It is present at every shared edge, creases included, and no certificate reading concedes it. The certificate's own concession is the crossing depth, and that is what should be decided within ε. D2 would refuse a stored edge whose residual is near ε only where its faces happen to be tangent, while the same residual beside a crease passes. That is one tolerance read two ways. Ev should be told plainly what "at most ε" covers: the crossing the proof concedes, on top of the ε every stored edge already carries.

**5. (T2).** Signed. I agree with leaving out the tier-3 clause, since it is already ratified twice nearby.

**6. Outside the fork** (tier 3 refusing a tie whose first-order angle is in the band): I agree it stays outside. I withdraw my round-1 proposal to make tier 3 refuse it. The certificate's text is right without it.

## For Ev

**Decision: the embedding certificate multiplies no rate by a length.** Beside a tangent contact it reads two things over each cell: the sign of the relative curvature, and one distance, the depth of the crossing it concedes, which must be within ε. (likely)

**Terms.**
- *ε*: the model's precision, 1e-9 m by default.
- *Band*: ε to K·ε, with K = 10.
- *Cell*: a piece of a face that the walk cuts.
- *Certificate*: the walk's proof that two cells meet only on what they share.
- *Tangent contact*: two faces leaving what they share along one ray. This is an edge's end (a cusp or a knife slit), a *tied vertex* (two edges leaving a vertex along one ray), or a *lens node* (two shared arcs crossing where the faces are tangent).
- *Relative curvature*: how fast the two faces bend apart there.
- *Rate*: the first-order sine at which a face leaves the contact. It is zero only to within the band.
- *Conceded crossing*: the stored faces may truly cross just beside the contact by a small depth, which the proof gives away.
- *Tier 3*: the checks before the embedding question. They classify each end and tie, and keep the result as a fact.
- *The asks*: your PR 8452 ruling. Boundary parts must be more than the band from the other face, and no face may lie wholly within the band of the other.

**What changes, and why.**
- **The run goes from the second-order reading (sure).** "Half the run squared times the relative curvature passes the band" decided again, at a second length, what tier 3 already decides at its own arm: that the curvatures are apart. It also stood in for the asks, which now read the faces' parting as distances. Measured on the lune of two tangent circles, the run decided nothing and the sign decided everything.
- **A tie's arm goes (likely).** The certificate used the arm three times: a first-order lever, a check that the slopes agree, and a sagitta. Each is replaced by signs plus the depth.
- **The other sites read signs (likely).** These are the five sites where the engine checks its own construction (a curve advances, a chart is one-to-one, a corner's edge leaves toward its face) and the corner leans. A sign times a width is the same sign. Banding the product only refused valid shapes when a cell was small: one valid body on main refuses because each of 64 pieces of an arc rises less than a band, although the whole arc rises 13 bands.
- **The vertex gap stays.** At a corner, the gap between two stored points is already a distance, and stays as one.
- **The cusp site.** It only names a refusal, on an edge tier 3 left unclassed. It reads the normals' sum by sign, with no cell reach.

**Why a sign alone is not enough (sure).** If the rate is not exactly zero, the faces can cross at a depth of rate² ÷ (2 × relative curvature). A sign says the curvature is above zero, not how far above, so it bounds nothing. The certificate therefore reads that depth over each cell as a distance in metres and requires it within ε. No arm, run or width enters it. Tier 3 never decided it, and it decides none of tier 3's facts again.

**How deep can a conceded crossing be?** You asked this on PR 8059 and were told "at most ε".

| contact | main today | after |
|---|---|---|
| edge end, at tier 3's stations | ε/(4K) | ≤ ε, read over every cell |
| edge end, between stations | **no bound is proved** | ≤ ε, read over every cell |
| tied vertex | ε/(4K) | ≤ ε, read over every cell |
| lens node | ≤ ε (the pencil's residual) | ≤ ε, unchanged |

Every stored shared edge also lies up to ε off the other face, at creases as well as at tangent contacts. That is tier 3's residual tolerance, and it comes on top of each row. So the answer you were given was true at the stations, at ties and at lenses, but unproved between an end's stations. This change closes that gap.

**Choices put to you.**
- **[REFUSE]: I recommend R1.** A cell whose sign or depth does not resolve is split. Where no smaller cell can help, the question refuses, naming the contact, with the recourse being the relative curvature's reciprocal. R2 promises that a contact never reaches the walk's floor, which its single-point reading does not guarantee.
- **[DEPTH]: I recommend D1.** The certificate's conceded depth is within ε. The edge's own ε is the stored edge's residual, accepted everywhere else, so stored faces may cross by up to 2ε beside a tangent contact. D2 would hold the sum within ε, and would refuse an accurate-enough edge only where its faces are tangent.

**Ratified text.** The second-order sentences in `[topology.tiers]` change, together with one added sentence of principle: "each reading is a sign, or a distance it concedes decided within ε; no rate is multiplied by a length." The old sentence was agent text you approved on PR 8059 ("sounds good!"). The change keeps the concession you asked about, and now proves it at every cell.

**Reversible:** yes. A length could be restored at any one site without touching the others.
