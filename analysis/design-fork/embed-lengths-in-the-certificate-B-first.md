## For Ev

**Recommendation (likely): the embedding certificate decides only signs.** Every rate it reads over a cell is decided by the sign of its enclosure, and none is multiplied by a length and held against the band. Each "is this more than the band?" is decided once, by whoever owns it, at a length of the body. Tier 3 owns the shape at an edge or vertex (ends, tied vertices, corners) and already decides it at the edges' own lengths. The asks own distances to the other face. Applied to the three kinds of length:
1. **Second-order reading and the lens pencil:** the sign of the relative curvature over the cell. No run is used, and nothing replaces it.
2. **A tie's arm:** it leaves the certificate. The certificate reads the sides' signs and the bends' signs. The arm stays in tier 3's tie fact, where it already is.
3. **The "five more" sites and the corner leans:** each reads a sign. Two readings look similar but are concessions, not levers, and stay as they are: the gap at a corner's vertex and the pencil's residual. Each is a distance in metres decided as zero within the band.

Terms. *Band*: ε to K·ε (1e-8 m at the default). *Cell*: a piece of a face that the walk cuts. *Certificate*: the walk's proof that two cells meet only on what they share. *The asks*: the distances from boundary parts to the other face that you ruled on in PR 8452, plus "neither face lies wholly within the band of the other". *Lever*: a rate multiplied by a length and compared with the band. *Relative curvature*: how fast two tangent faces bend apart (1/m). *Sagitta*: half the curvature times a length squared, the gap that bend opens over that length. *Tier 3's end and tie*: an edge where two faces meet tangent (a cusp or a knife slit), and a vertex where two sides leave along one ray. Both are already decided by tier 3 and kept as facts. *Concession*: a place, inside the band beside what two faces share, where the proof does not claim the faces stay apart.

**Premise check: the three kinds are one question.** Each one asks where "tolerates the geometry being ε off" is decided. At first order the code already answers this: `departing` reads a face's side of a separator by sign alone. Its doc gives the reason: holding the band against an engine-chosen separator would make the verdict depend on the engine's choice. The three kinds of length are the other places that still answer the question inside the certificate.

**Premise check: the second-order sentence decides tier 3's fact a second time (sure).** On PR 8059 ("sounds good!", 2026-12-03) you put the tied vertex with tier 3, next to the edge end. The clause also says the question "reads from the verdict what tier 3 decided there … and decides none of it." Tier 3 already decides each of these at its own length:
- **Edge end:** tier 3 decides that the curvatures part, as a sagitta past the band over the edge's own reach (check 4's wedge reading).
- **Tied vertex:** tier 3 decides it as a sagitta past the band at the shorter tied edge's extent (`tied_vertex`). That extent is the tie's arm.

So the certificate's "sagitta at the run" decides the same fact again at a different length. Its "sagitta at the tie's arm" decides it again at the *same* length. The measurement agrees: on the lune, the run decided nothing, and the curvature's sign decided every read.

**Why a sign is enough (likely).** Within a cell, a strictly signed rate proves no crossing for every body the enclosure holds, by Taylor's theorem. The one exception is the concession you asked about on PR 8059 ("by how much? < eps?"), and that concession is set by the first-order terms and the curvature, not by the run. What the lever added was robustness: "would a body moved by ε cross?" That question has two halves, and each now has an owner:
- **Is the contact a determinate tangency at all?** Tier 3 answers this, and refuses one that is in the band.
- **Do the faces part by more than the band anywhere?** The asks answer this. They check boundary parts, the rest of edges that leave what is shared (PR 8521), and that neither face lies wholly within the band of the other.

A sliver, a tongue or a too-thin lune is refused by an ask, by name, so no length in the certificate is needed for it.

**Worked example: the lune.** Two internally tangent circles, extruded, with a cusp edge.
- **Today:** cells holding the cusp read a relative curvature in [0.11, 0.71] 1/m and certify by the sagitta at the run.
- **Under this rule:** the same cells certify because that enclosure is positive. Cells whose enclosure straddles zero split, as they do today.
- **A lune thin enough that it never parts by the band:** the cells would still read a positive sign. The asks refuse it, naming the face that lies wholly within the band of the other, and so does tier 3 if the cusp is in the band at the edge's reach.

**The answers as final states.**
- **A. Signs only (recommended).**
  - **What it makes true:** no length remains in the certificate. The runs tier 3 keeps for the question lose their last reader and go. The second-order refusal "at once" is left only where no analytic carrier exists to read. The `leaves_line` witness certifies: its edge rises 1.3e-8 m over its span, every piece reads positive, and today no piece decides because each piece's rise is under the band.
  - **What it leaves possible:** at a point scalar a sign is the stored body's, to rounding. The verdict's robustness rests on tier 3 and the asks being present, so the unit must not land before the asks do (its row already says so).
  - **Reversible:** yes.
- **B. A magnitude at a length of the cell** (its reach, or the ball the concession covers).
  - **Rejected (sure):** it is the defect the five-more row documents. A smaller cell decides less, so a valid body that the walk refines far enough cannot pass. It also decides tier 3's fact a third time.
- **C. A magnitude at a length of the faces, read in the certificate** (an edge's own length, or tier 3's arm: what the tie does today).
  - **What it does:** it works, and it is sound.
  - **Why not:** it is a length gating the proof, against your PR 8452 ruling, and the same fact decided in two places. Where the two lengths differ, the two verdicts can disagree.

**The lens node.** A lens is two faces tangent at a vertex between two arcs they share. Tier 3 keeps no fact there (open row `tier-3-keeps-no-tie-at-a-lens-node`), so the pencil's reading is the only one.
- Under A, the pencil reads the sign of its relative curvature, and the asks refuse a lens too thin to part (likely).
- Whether tier 3 should also decide a lens node's tangency, as it does an end's, is a separate question about what tier 3 accepts as legal. The certificate's soundness does not need it.

**A tie's first-order check (unsure).** The tie reading has one check that is not about parting:
- **What `level` does:** it requires that the two tied sides' slopes at the vertex agree to within ε, at the arm.
- **Why it matters:** this is what holds the conceded crossing at a tie within a fraction of ε deep. Tier 3 keeps a tie whenever its first-order angle is merely not decided apart, which allows an angle within the band. That alone would allow a conceded crossing up to about K·ε/4 deep (2.5ε at K=10).
- **What I'd do:** move `level` into tier 3's tie decision. A tie is kept only where its first-order term reads zero at its arm, and an in-band one is refused by tier 3. Then the certificate reads the fact and holds no arm at all.
- **Alternative:** keep `level` in the certificate as a concession. That leaves the arm in the certificate.

**Ratified text I would change.**
- **`[topology.tiers]`, the second-order sentence.**
  - **Old:** "the parting is read one order up: half the run squared times their relative curvature passes by more than the band, the two curvatures decided apart. A cell holding such a contact is read by that reading and never cut down to the walk's floor; where the curvatures are not decided apart it refuses at once as ambiguous, naming the contact, its recourse the relative curvature's reciprocal ([tolerance.epsilon])."
  - **New:** "the parting is read one order up, over each cell, by the sign of their relative curvature, decided as a face's side is at first order. That the two curvatures are decided apart is tier 3's end or tied vertex, read and never decided again, and so is its refusal and recourse, the relative curvature's reciprocal ([tolerance.epsilon])." The existing "Where tier 3 holds no fact, that reading is the only one" then covers the lens.
  - **Provenance:** agent-written in commit be8bc208c3 (PR 8059), approved by you as "sounds good!" after your questions about the conceded depth. The change keeps that concession and changes only the margin.
- **After "no length gates that proof", add:** "each rate it reads over a cell is decided by its sign alone."
- **Tier 3's tied-vertex clause:** only if you take the `level` move above.
- **Superseded, not edited:** the PR 7095 rule "metered at the reach of the faces it governs" drove the five-more row's "which lever is each site metered at". PR 8452 is the later redesign and replaces it, so that row's answer becomes "a sign" at each site.

## For the orchestrator

- **Evidence I relied on.** I ran nothing. I used the brief's measurements: the 269 rows with run-levered `parts` and `curves_off` turned off, and the lune's reads.
  - **What is unmeasured:** the five-more sites and the tie decided by sign under the same rows, and the 275 census tests. The unit's measure-first should run the mutant "every site at `Band::enclosure_sign`" before cutting. Any body that newly certifies needs an ask that would still refuse its in-band neighbour.
- **What is a concession, not a lever, and stays banded:**
  - `on_vertex` (`SELF_INTERSECTION_CORNER_VERTEX`): a gap × chart speed, a distance between two stored points.
  - `pencil`'s residual R decided within the band (Ev, PR 8077).
  - `is_zero` on carriers.
- **The cusp (`injective::cusp`)** only picks the name of a refusal, on an edge tier 3 left unclassed; it gates no certificate. Its honest form is "the normals' sum is not decided nonzero", with no reach. This is low stakes.
- **`monotone`:** the eigenvalue with J's columns at unit length, read by sign. **`leaves_line`, `leaves_graph`, `monotone_run`:** each rise or advance read by sign. A corner being a corner rather than a tie is already decided by tier 3's `tied_vertex::tied` (sine × shorter extent).
- **Two descriptions of the conceded first-order depth disagree; please trace them.**
  - At an edge end, `curving`'s doc takes the rate to be "zero to the band" from tier 3's End.
  - At a tie, `level` requires zero at ε, at the arm (doc: "within ε/(4K)").
  - Tier 3's `tied` keeps in-band first-order ties. I did not check what check 4's End requires at first order. If it is only "not decided apart", the edge-end concession can reach about K·ε/4 deep. That would contradict what Ev was told on PR 8059 ("at most ε deep"), and it is a defect independent of this fork. File it if confirmed.
- **Tie impact today:** per the `Facts::ties` doc, tier 3 produces no tie the question reads, because the arm that fails to cross gives an empty list. Only `Boundary::with_tie` fixtures reach `tied_parted`. So the tie change moves no body today.
- **The pencil's `ball = √(2·band/κ)`** is a split guard, not a proof gate. With κ read by sign, a tiny κ makes the ball huge, and the cell then refuses `Unread` at once. That is correct, but pin it.
- **Not read:** `clearance.rs` `Bound::pair`; the heads `origin/embed/near-run` and `origin/embed/wedge-clears`; ERROR-DESIGN E7, which describes the local second-order certificate and should be re-read with the sentence change; whether `TiedVertex::arm` has readers outside `injective.rs`. I checked tier 3's End at its reach only from comments: check 4's `edge_wedge_over` is fed by `WedgeReach` bounds in `validate.rs`, and `tangent_second_order` gives the sagitta over a folded arm.
- **Shallow checkout:** `git log -S` found be8bc208c3 for the second-order sentence; the merge was PR 8059.
- **No off-question defect filed:** I am read-only. The depth discrepancy above is the candidate.
