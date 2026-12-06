## For Ev

**Recommendation: no length stays in the certificate. A number in it is a sign, a distance, or one of tier 3's facts, and only a distance meets the band.** (likely)

1. **The second-order reading and the pencil read the sign of the relative curvature over the cell.** No run, no sagitta. (likely)
2. **A tie's arm leaves the certificate.** The question reads the tie tier 3 kept and proves by signs. (likely)
3. **The "five more" sites are a different defect with the same cure.** They are signs of the proof's own scaffolding, and they lose their widths. (likely for the rule; each site is unsure until read)

**Terms.**
- *ε*: the model's precision, 1e-9 m. *Band*: ε to 10ε. A distance inside it refuses as ambiguous.
- *Certificate*: the proof that two cells (pieces of two faces) meet only on what they share.
- *Tier 3*: the validity checks that run before the embedding question. They classify each edge and vertex and keep the result as a fact.
- *End*: an edge where two faces leave in one tangent plane to the same side (a cusp or a knife slit). *Tied vertex*: the same at a vertex, where two edges leave along one ray.
- *Relative curvature* κ: how fast two tangent faces bend apart. *Sagitta at a length L*: κ·L²/2, the gap that bend opens at L.
- *Run*: how far the narrower face reaches from what the two share.
- *The asks*: the distances your PR 8452 ruling put in place of the lever (boundary parts to the other face; neither face wholly within the band of the other).
- *Enclosure*: an interval proved to hold a value. A sign read "at the enclosure" is certain for the geometry as stored.
- *Pencil*: the reading at a point where two faces share two edges that cross and are tangent there.

### Premise check: the three kinds are not one question

**Kinds 1 and 2 are tier 3's facts decided a second time.**
- Tier 3 already decides, at each end, that the sagitta at its own arm passes the band. It decides the same at each tied vertex, at the tie's arm, and keeps both as facts.
- `[topology.tiers]` says the question "reads tier 3's facts from its verdict, never re-deciding one over a cell". That is agent text you approved in November.
- The question re-decides both anyway: the same sagitta, over its cells, at a length it was handed.

**The sagitta at the run is also the lever you just removed, one order up.**
- κ·L²/2 past the band means exactly: the faces leave each other's band within their run.
- That is what the asks now read as distances. A tangent pair too thin to open past the band has an edge that never leaves the band, or a face wholly within it, and refuses by name.
- It is a distance read off surfaces continued past their faces, which the clause forbids elsewhere.

**Kind 3 is something else.** Each site asks a sign of something the engine itself chose or of one face alone: a curve advances along a chosen axis, a ray it drew lies inside a corner, a chart is one-to-one over a cell. Your test on PR 7095 applies: "the margin is needed/used for things that must tolerate the geometry being eps off from real." A choice of axis is not such a thing.

**What all three are evidence of.** The code has one tool for every decision: a rate times a length, against the band. So every sign acquired a length. You asked on PR 8059 why a margin is not "always just K eps". With the lengths out, it is.

### 1. The second-order reading and the pencil

**Final state.**
- The certificate proves the two cells meet only on what they share by the relative curvature being of one strict sign over the cell.
- That the curvatures are apart to ε is tier 3's fact (the end).
- How far the faces part is the asks'.

**Example (the measured lune, two tangent cylinders, run 2.0 m).**
- Every read that passed had κ between 0.11 and 0.71 per metre and a sagitta of at least 0.22 m, which is 2·10⁷ bands. Every read that did not pass had a κ enclosure straddling zero.
- The run decided nothing. The sign decided everything.
- The faces lie within the band of each other for about 0.2 to 0.4 mm from the edge (√(2·band/κ)). Past that the asks see a real gap.

**The same lune made thin** (sagitta at the run under one band). Today the lever refuses it. After: its far edge never leaves the band of the other face, and it refuses naming that edge.

**What it leaves possible.** Beside the contact the stored faces may cross by less than ε. That is conceded today on tier 3's word, and stays so. You asked this on PR 8059 ("by how much? < eps?").

**The pencil.** Same change: the sign of the curvature along its one direction. Tier 3 holds no fact at such a point, so the sign and the asks are the only readings there. Nothing decides "curvatures apart to ε" at that point. I think that is right, but it is the least certain part. (unsure)

### 2. A tie's arm

- The arm is the shorter tied edge's length. Tier 3 decided the tie at it.
- The question uses it three times:
  - a first-order lever on the two faces' opening. This is the lever your ruling removed, at another length.
  - a check that the two edges leave along one ray. This re-decides the tie.
  - the sagitta. This re-decides the tie again.
- **Final state.** The question finds the tie's two edges by name, and requires the faces on opposite sides of the tie's plane and the two edges' relative bend of one sign. The arm is not handed to the question at all.
- So yes: it is "a length gating that proof" in the ruling's sense. (likely)

### 3. The "five more" sites

| what the site decides | what it is | final state |
|---|---|---|
| a chart curve advances along an axis; a chart is one-to-one over a cell | a sign of the engine's own construction | sign at the enclosure, no width |
| a corner's other edge leaves toward its face; a drawn ray lies inside a corner | a sign of one face's corner | sign at the enclosure, no width |
| two normals are opposed (the cusp site) | tier 3's fact, the end | read from tier 3 |
| two edges' ends are one point (chart gap × chart speed) | a distance in metres | stays; the speed converts units and is not a lever |

- None is a distance to the other face, and the ruling's sentence was not written about them. They go on Ev's PR 7095 test, not on PR 8452.
- **Witness that the widths do harm.** A valid body on main refuses today because a short arc rises 1.3e-8 m off a line, and each of the 64 pieces it is read in rises less than a band. Every piece's rise is certainly positive.
- That a corner is not too sharp to tell from a tie is tier 3's decision and stays there.

### Ratified text

`[topology.tiers]`, as PR 8521 leaves it. This is agent text you approved on PR 8059 after questions ("sounds good!").

- *Old:* "the angle between them is zero and the parting is read one order up: half the square of a face's run, how far it reaches from what they share, times their relative curvature passes by more than the band, the two curvatures decided apart. A cell holding such a contact is read by that reading and never cut down to the walk's floor; where the curvatures are not decided apart it refuses at once as ambiguous, naming the contact, its recourse the relative curvature's reciprocal ([tolerance.epsilon])."
- *New:* "the angle between them is zero and the parting is read one order up: their relative curvature is of one sign over the cell, so the cells meet only on what they share. That the two curvatures are apart is tier 3's fact where it holds one (an end, a tied vertex), and how far the faces part is asked by the distances above; neither is read again over a cell. A cell holding such a contact is read by that reading and never cut down to the walk's floor; where no cell resolves the sign it refuses naming the contact, its recourse the relative curvature's reciprocal ([tolerance.epsilon])."
- The recourse is unchanged. It is `[tolerance.epsilon]`'s own lever for a tangency.
- "Refuses at once as ambiguous" describes tier 3, which refuses an in-band bend before the question runs. The question itself has never refused that way.

**Optional sentence**, after "no length gates that proof, and it answers for no part of a boundary":
- "A sign the proof needs of its own construction is read at its enclosure and held against no band."
- Without it, item 3 is a rule only in a row of the tracker. (likely owed)

### Alternatives

- **Keep a length for the second order** (the tie's arm, the shared edge's length, or a run kept only for this).
  - It keeps a margin on the curvature between tier 3's stations along an edge.
  - It also keeps two homes for one decision, and a length the ruling's reason removes.
  - I lean against. Nothing on main needs it: with every lever answering true and the curvature read by sign, no pinned verdict moved over 269 rows.
- **Lever at 1/κ**, as `[tolerance.epsilon]` names for a tangency. That lever belongs to tier 3's decision that the contact is tangent. In the certificate it would be the asks' distance a third time.

**What would change this.** A body that passes tier 3 and the asks, has its curvature signed over every cell, and still crosses itself by more than ε. I looked for one and found none. The place to look is an end that is tangent at tier 3's stations and not between them.

**Confidence.** Kinds 1 and 2 are second decisions of tier 3's facts: sure, read from the code. The sagitta at the run is the asks' distance: sure. Sign alone is sound: likely. The site table: likely for the rule, unsure per site.

## For the orchestrator

**Corrections to the brief.**
- On main an in-band sagitta does not "refuse at once": `curves_off` false gives `EndRead::Undecided`, which splits unless stuck. The at-once refusals are `EndRead::Never` and tier 3's own (`WedgeVerdict::InBand` at the bend or end rung, `TieRefused::InBand`).
- Tier 3 already decides the end's sagitta (`edge_wedge.rs`, `MaterialReads::after_positive`, `Margin::sagitta(signed, station.arm)` at `MATERIAL_CUSP_SIDE`) and the tie's (`tied_vertex.rs`, which also has a `lune` width check). `rest_facts.rs`'s module doc says the question "reads these and decides none of them".

**For the unit.**
- `curves_off` becomes the sign at `Band::enclosure_sign()`. `second_order_edge` and `end_parted` lose `extent`, and `EndRead::Never` keeps only "no analytic carrier".
- The pencil likewise. Its ball √(2·band/κ) that routes `Smaller` against `Unread` is a length from the geometry that gates no proof. I did not trace that routing.
- `tied_parted`: `parts(.., tie.arm)` goes and the bend's sagitta becomes a sign. `level` cannot simply be dropped: its doc says the side found on ψ "is not checked to be the tie's edge", and `level` is what holds the two sides tangent. It is replaced by matching the sides to `tie.edges` by key.
- `Tie.arm`, `Facts.edge_runs`, `Facts.vertex_runs` and the empty-tie-list defence in `departure` then have no reader.
- A target a gate can hold: `injective.rs` builds no `Margin::levered` and no `Margin::sagitta`. Any site the lane finds that needs one comes back by name.
- The 269-row mutant left the tie's arm untouched and did not touch kind 3. Kind 3 will move verdicts (more bodies certify, the `leaves_line` witness among them); each is listed with a neighbour that still refuses.

**Unchecked.**
- I read `parts`, `curving`, `curves_off`, `second_order_edge`, `end_parted`, `tied_parted`, `first_order`, `extent_of`, `on_vertex`, `cusp`, and the heads of `monotone` and `pencil`. For `leaves_graph`, `leaves_line`, `monotone_run`, `ray_inside` and the strip-end leans I relied on the five-more row.
- Whether tier 3 decides every corner's angle at a margin, or only pairs it already reads as tied.
- The asks on one face against itself (a horn). `part_distance.rs` on `origin/embed/near-run` says "each pair of faces"; a horn then has tier 3's tie as its only tolerance decision.
- The hole in `a-wedge-end-is-legal-by-its-stations-not-certified-along-the-edge` exists before and after. A length-free form closes it per cell: the conceded crossing depth is at most rate² ÷ (2·κ), a distance compared with ε. Not asked, not recommended here.
- Provenance: the checkout is shallow. The second-order sentence traces to `be8bc208c3` (PR 8059). "Never re-deciding one over a cell" appears by 2026-11-13 (PR 6893's fork); its first writing could not be traced.
- Nothing was built or run.
