**Recommendation: the embedding certificate multiplies no rate by any length.** Every reading it rests on is one of two kinds:
- a sign, read off an enclosure;
- a distance: conceded beside what two cells share and decided within ε, or showing a piece clear of a separator and decided past the band.

Beside a tangent contact, each cell is read twice:
- the sign of the two faces' relative curvature;
- the depth to which the faces could cross there, decided within ε.

On the two choices, I recommend R1 and D1 (below). (likely)

**Terms.**
- *ε*: 1e-9 m. *Band*: ε to K·ε, 1e-8 m at K = 10.
- *Cell*: a piece of a face the walk cuts.
- *Certificate*: the walk's proof that two cells meet only on what they share.
- *Enclosure*: an interval proved to hold a value. A sign read off it is certain for the body as stored.
- *Tangent contact*: two faces leaving what they share along one tangent: an edge's end (a cusp or knife slit), a tied vertex (two edges leaving along one ray), or a lens's node (two shared arcs crossing where the faces are tangent).
- *Relative curvature*: how fast the two faces bend apart there (1/m).
- *First-order rate*: the small angle at which a face still leaves the contact.
- *Depth*: rate² ÷ (2 × the least relative curvature over the cell). It is the deepest the two could cross, and it is a distance, so no length of the faces enters it.
- *The asks*: your PR 8452 distances from boundary parts to the other face, and "neither face lies wholly within the band of the other".

**What goes.**
- The run (how far the narrower face reaches), at first and second order.
- The tie's arm (the shorter tied edge's length).
- The cell and piece widths at five sites that prove one face's own presentation (a curve advances, a chart is one-to-one, a corner's edge leaves toward its face).

Each was a rate × a length held against the band. Each now reads a sign. That the two curvatures are apart stays tier 3's fact. How far the faces part stays the asks'.

**Why a distance is needed beside the sign.** A strict sign of the relative curvature over a cell does not bound how deep the faces may cross near the contact. As the least curvature over the cell tends to zero, the depth grows without limit. So the certificate must read the depth itself, as it already reads two other conceded distances: the gap at a corner's vertex, and the pencil's residual at a lens.

**How deep the conceded crossing can be.** You asked this on PR 8059 and were told at most ε. In metres, with K = 10:

| contact | main today | after |
|---|---|---|
| edge end, at tier 3's stations | ε/(4K) | ≤ ε, every cell |
| edge end, between stations | **no bound proved** | ≤ ε, every cell |
| tied vertex | ε/(4K), every cell | ≤ ε, every cell |
| lens node | ≤ ε, every cell | unchanged |

At an edge's end and at a tied vertex, the shared edge's own certified error (≤ ε) adds to the figure. At a lens node the ε already includes it. The answer you were given holds on main only where tier 3 read the contact. Between tier 3's stations nothing bounds the depth today. The change closes that.

**Text** (`[topology.tiers]`, the second-order sentences as PR 8521 leaves them):

> "the angle between them is zero and the parting is read one order up, by two readings over each cell: their relative curvature across the contact is decided one sign, as the first order decides each face's side; and how deep the two could cross beside the contact, for the angle the first order leaves there, is bounded as a distance and decided within ε, a crossing the proof concedes. That the two curvatures are apart is tier 3's fact where it holds one (an end, a tied vertex), and how far the faces part is asked by the distances above; neither is decided again over a cell. A cell where either reading does not resolve is split, and where no smaller cell can resolve it the question refuses naming the contact, its recourse the relative curvature's reciprocal ([tolerance.epsilon]). Where tier 3 holds no fact, these readings are the only ones."

After "no length gates that proof, and it answers for no part of a boundary.", add:

> "Each reading it stands on is a sign, read off its enclosure and held against no band, or a distance, decided within ε where the proof concedes it beside what the cells share and past the band where it stands a piece clear of a separator; no rate in it is multiplied by a length."

The old text is agent text you approved on PR 8059 ("sounds good!") and PR 8452.

**Choice 1, the refusal: R1 (as in the text above), or R2.**
- R2 keeps "never cut down to the walk's floor": it refuses at once where the relative curvature, read at one point of the contact, is not one sign.
- I recommend R1. Near a point where the relative curvature passes through zero, R2's point read almost never lands within rounding of the zero. Those cells split to the walk's stop under either choice, so R2 promises what it cannot do.

**Choice 2, what "within ε" covers: D1, or D2.**
- D1: the depth and the shared edge's own error are each within ε, so the faces cross by at most 2ε beside a tangent contact.
- D2: their sum is within ε.
- I recommend D1. The edge's error is already certified to ε, and D2 would spend that ε a second time, refusing valid bodies. 2ε is inside the band, so it is no definite interference.

**What you would be accepting.**
- No length anywhere in the certificate.
- One new distance read over every cell beside a tangent contact.
- A bound where main has none (between an end's stations).
- Crossings of up to 2ε conceded beside tangent contacts (D1).
- It is reversible site by site.

**Confidence.**
- A sign alone does not bound the depth: sure.
- The table: sure at the stations, the tie and the lens; likely between stations.
- R1 and D1: likely.
