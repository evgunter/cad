**Recommendation: the embedding certificate holds no length. Each reading in it is a sign or a distance. Beside a tangent contact it reads two things over each cell: the sign of the relative curvature, and how deep the two surfaces could cross there, decided within ε.** (likely)

**Terms.**
- *ε*: the model's precision, 1e-9 m. *Band*: ε to K·ε, with K = 10.
- *Certificate*: the proof that two cells (pieces of two faces) meet only on what they share.
- *Tier 3*: the validity checks that run before the embedding question. They classify each edge and vertex at fixed stations and keep the result as a fact.
- *Tangent contact*: two faces leaving what they share with zero angle between them. An *end* is one along an edge, a *tied vertex* one at a vertex, a *lens node* one at a point where two shared edges cross.
- *Relative curvature*: how fast two tangent faces bend apart. *Sagitta at a length L*: curvature × L² ÷ 2, the gap that bend opens at L.
- *Rate*: the small angle at which a face actually leaves the contact, as stored.
- *Depth*: rate² ÷ (2 × relative curvature). It is how far two surfaces that leave at that rate and bend apart can pass through each other before they part.
- *The asks*: the distances your PR 8452 ruling put in place of the lever.

**What the three kinds of length were.**
- **The second-order run** did two jobs. It decided again, over cells, that the curvatures are apart, which tier 3 had already decided and kept. It also said the faces part by more than the band within their reach, which the asks now read as distances.
- **A tie's arm** did the same at a vertex, and it also bounded the depth.
- **The "five more" widths** multiplied signs of the proof's own scaffolding (a curve advances along a chosen axis, a ray lies inside a corner). A width does not change a sign. It only made small cells fail: a valid body on main refuses because each of 64 pieces of an edge rises less than a band, though every rise is certainly positive.

**What a sign alone does not give.** A relative curvature that is barely positive bounds no depth. So the certificate reads the depth itself, as a distance. No length of the faces enters it, and tier 3 never decided it.

**How deep can the conceded crossing be** (your question on PR 8059):

| contact | main today | recommended |
|---|---|---|
| edge end, at tier 3's stations | ε ÷ 4K (2.5·10⁻¹¹ m) | within ε, over every cell |
| edge end, between stations | **no bound is proved** | within ε, over every cell |
| tied vertex | ε ÷ 4K, over every cell | within ε, over every cell |
| lens node | ε | ε, unchanged |

- Beside each, the shared edge is itself stored to within ε of each surface, as every edge is.
- You were told "at most ε". That holds wherever main bounds the depth. Between an end's stations main proves nothing. An open row records that; no body is known to reach it.

**Example.** Two tangent cylinders (the measured lune, run 2.0 m). Every cell that certified had a relative curvature between 0.11 and 0.71 per metre and a sagitta of at least 0.22 m at the run, 2·10⁷ bands. The run decided nothing. The same lune made thinner than a band refuses through the asks, naming the edge that never leaves the band.

**My answers to the marked choices.**
- **When a reading does not resolve (R1).** The cell is split. Where no smaller cell can resolve it, the question refuses, naming the contact. I prefer this to promising that such a cell is "never cut down to the walk's floor": that promise fails where the curvature changes sign at one point of an edge.
- **What "within ε" covers (D1).** The depth alone. The edge's own stored error is a separate allowance the model already makes on every edge. Adding the two would refuse valid bodies whose edges are stored near ε. The stored faces may then cross by up to 2ε beside a tangent contact.
- **The sentence of principle.** I would let a distance in the certificate be decided either way: within ε where the proof concedes it, or past the band where it shows a piece clear. As drafted it allows only the first. One existing reading is the second: a piece that does not touch what the faces share is read as more than the band off the other. Read by its sign alone, a face that bulges to within the band of the other, away from what they share, would certify or refuse according to how the walk happened to cut the cells.

**What you would be accepting.**
- No run, tie arm, cell width or piece width in the certificate.
- One new reading, the depth, at ends and tied vertices.
- More bodies certify at the five-more sites; each is listed by the unit with a neighbour that still refuses.
- Reversible: any reading could be given a length again without touching the others.

**Not settled.** A measurement is running with every such site read as a sign. Any body it newly certifies at a tangent contact has to be re-read with the depth in place before it counts.

**Confidence.** The lengths decide nothing the asks and tier 3 do not: likely, and the measurement on 269 rows agrees. The numbers in the table: sure for the tied vertex and the lens node, likely for the end. D1 and R1: likely.
