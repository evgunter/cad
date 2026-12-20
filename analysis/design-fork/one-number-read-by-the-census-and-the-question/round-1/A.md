## Recommendation

**Within one solid, the embedding question is the only reader of a meeting that no tie states. The census reads one solid's cells only where a tie names them.** A tie here means a confirmed record or a point key. At a tie the census confirms the record (a record with no witness is stale) and reads the sides there, keeping that on the verdict for the question. The census looks for touches that no record backs, and refuses them as `UnrecordedContact` or `EdgeFacePierce`, only between cells of two different solids, which is the only place the question is never asked. So `pair_vertex_face`, `ef_overlap_lane` and the other discovery sweeps (vertex–vertex, vertex–edge, edge–edge, planar face pairs, pierce and crossing, self-touch points with no tie, `sweep_same_solid_tangent_lines` as a discovery lane) stop reading pairs of cells of one solid.

**Why.** Each decision should have one reader, and that reader should be the one whose scope covers the whole decision.
- Within one solid, "pieces that do not meet are more than K·ε apart" is already the question's promise (`[topology.tiers]`). It covers every face pair of the solid and every surface kind, and Ev approved a per-solid scope in PR 7068 ("yes" to part 1).
- The census's search within one solid is planar only and partly unbuilt: README, "the other same-solid distinct-key curved pairs stay undetected until C9/C6".
- `[topology.tiers]` already divides the work this way: "tier 3′ confirms each record and reads the sides at every tie … the injectivity question … examines everything else of both faces. A meeting no tie states is a crossing". Only the census's older clauses still give it the search inside one solid.
- The question is the later redesign. By `docs/prompts/designer.md` §2 the clauses it replaced give way.

Confidence: **likely**. I am sure of the direction; what is left to check is listed under "What it costs".

## Premise check (§1)

1. **The duplication covers the whole solid, not only the cells beside a shared cell** (sure). The census's vertex–face pass reads 5v1 against P as cells that share nothing (`pair_vertex_face` skips only a vertex on the face's own boundary). Inside one solid, the question also reads cells that share nothing ("Pieces that do not meet", through the walk: `BandGap` or `Crosses(Coincidence)`). The measured bodies sit beside a shared edge only because that is how the near-run rows are built. A rule that narrowed the census only "beside a shared cell" would leave the census reading the same promise everywhere else in the solid, and would need its own copy of the question's `parts_beside` test, kept in step by hand.
2. **On main the finish does not ask the question** (likely; I checked by grep). Nothing in `finish.rs`, `validate.rs` or `props.rs` calls `clearance::embedded`. Its only caller outside the rows is `shell.rs`'s cavity gate. The gate unit `work/embedgate/the-at-rest-gate-certifies-embedding.md` is still `dispatched`. So "at the finish the census's refusal is reported first" is true on main only because the census is the only reader there. Order of work: **the narrowing can land only together with, or after, the gate asking the question at every certifying scalar.** Before that, the in-band bodies would finish with nothing reading them.
3. **The census reads the band in a way that splits one decision into two stories.** It decides the residual three ways (`signed_zero_reading`): a Zero is `UnrecordedContact`, an in-band reading is `CensusEscalated` (via `read_undecided`), and past the band is silent. That gives one decision two stories, which `[tolerance.recourse]` (i) and (iv) forbid. The question's part ask reads it two ways (`Read::Clear` or `InBand`), so it gives one story. On the L body the census also raises two `BoundaryCrossesItselfUndecided` at the same untied touch: a third finding for one fact.
4. **This is barely a fork.** One answer is plainly right. It still needs an `[ev]` PR, because it changes ratified clauses (below).

## Ratified text to change (§2)

- **`[topology.records]`**: "Inside one op's result it is that op's defect, refused typed." Change to: between two solids of one op's result, it is that op's defect, refused typed. Within one solid, a touch no record backs is a meeting no tie states, which the embedding question refuses (`[topology.tiers]`). Provenance: `474169649b2` (2026-10-11), an `[ev]` PR on D10/D1 (iii). Ev approved agent text; it predates the per-solid question of PR 7068 (2026-11-18).
- **CONTACT-DESIGN** (`crates/topo/README.md`):
  - The preamble's "`UnrecordedContact` inside one group of the body" becomes "between two solids of one group".
  - C2's sentence beginning "Within one solid, two distinct-key curved faces … are discovered like any touch … that discovery is the C9 exclusion ring for same-solid pairs" retires as discovery. The line lane stays as the confirm lane for a face–face record.
  - The tier 3′ composition paragraph ("same-solid distinct-key pairs … discovered (C2), and the other … stay undetected until C9/C6") retires.
  - The Open item "the C9 exclusion ring for same-solid distinct-key curved pairs" closes: the question is that ring.
  - Provenance: README ratified at #178 and #965, early, before the question existed.
- **`[topology.tiers]`**: tier 4's "a global coincidence census" should say what the census covers, namely the meetings between solids and every tie. Add one sentence to the finished-body paragraph: tier 3′ looks for touches no record backs only between two solids; within one solid, that is the embedding question's. The division of labour is already in this clause, so this is a clarification, not a reversal. I could not establish provenance: the checkout is shallow, and `-S` lands on graft-era commits. Fork row 287 (PR 7068) shows Ev approved the per-solid scope and said between-solids belongs to the census.
- **`[topology.census]`** keeps "one number per cell pair", which now has one reader per pair. Add that within one solid, the number between cells that do not meet, beside what they share or not, is the question's.

## The answers as final states

**A — ties go to the census, everything else in one solid goes to the question (recommended).**
- What it makes true: one number, one reader, one spelling and one finding family (`Embedding`, "the boundary meets itself off its records"). That family text is the right story for a self-touch with no record, whichever arm the gap read: Zero, in band, or a crossing.
- The census keeps one job everywhere: it confirms records on both sides of a solid boundary with the same lanes, it reads the sides at ties, and it searches only between solids. `UnrecordedContact` then means only what its family says, "a contact disagrees with its records", between two solids.
- The plane-only and curved-unbuilt asymmetry inside a solid goes away.
- Worked example, the L body. The census reads no untied pair of S and P, so it raises no `VertexOnFace{5v1,P}`, no `EdgeFaceOverlap`, no `VertexOnEdge`, no `EdgeEdgeOverlap` and no `Undecided`. The question asks S against P beside edge 1v1, reads stranger edge 4v1 at about 1e-8 inside the band, and refuses `Sliver{NearPart{shared 1v1, stranger 4v1}}`: one finding naming the part, the face and the gap. "L clear" stays `Ok` and `Embedded`.
- If an op recorded (5v1, P), the census would confirm the record and read the sides there, and the question would read the record as a tie.
- Easy to reverse: the sweeps stay for pairs between solids, and the change is a scope filter (`census_cell_solid` already exists).

**B — only the cells beside a shared cell go to the question.** The census skips a vertex–face or edge–face pair when the cell's face shares a cell with the other face. It loses for three reasons:
- it leaves both readings in place for cells of one solid that share nothing;
- it duplicates the question's `parts_beside` rule inside the census;
- it splits one promise across two readers along a geometric line.

**C — the census keeps the reading inside one solid; the question defers to it.** The census reads only plane faces, so the question would have to defer by surface kind: two owners of one promise, decided by kind. It would also keep the census's two stories (Zero is a contact, in band is an escalation), against `[tolerance.recourse]` (i) and (iv). It contradicts `[topology.tiers]` as approved by Ev in PR 7673 ("A part off what they share", on every kind). It loses.

**D — the readings split by arm: the census reads Zero (a touch wanting a record), the question reads the band.** The question still has to read the Zero to decide "more than the band", so the number is still read twice, and one decision gets two stories. It loses.

**E — both stay, and the finish deduplicates or orders their findings.** Two readings kept in step by hand, which is a patch. It loses.

**F — the question takes over everything inside one solid, record confirmation and tie sides included.** Records would then be confirmed by two engines depending on whether the cells lie in one solid or two. That is worse ownership than A, and the question would start deciding a fact again rather than reading it off the verdict (`[topology.tiers]`: it "never decides one again over a cell"). It loses.

## What it costs, and what to check

- **Diagnostics inside one solid.** `CuspEdgesMissing` and `MaterialOnBothSides` ("found by the same-solid sweep for a pair that shares no edge and no record") and `FaceThroughEdgeWedge` ("an edge lies in a face of its own solid") are refined causes of a meeting with no tie. Under A, an unrecorded case becomes the question's coincidence or crossing, and the cause is lost. A recorded case still gets that reading through the record's confirm. I judge this acceptable, since the body is refused either way and the family text is the same (likely). The lane should class every census arm in a table, "tie reading" or "untied discovery", rather than by name.
- **Rows move.** Census rows that build one solid with an unrecorded touch and pin `UnrecordedContact` re-pin to the question's finding. The log counts about 190 workspace tests that build self-touching solids on purpose. Those with a record stay the census's.
- **Cost.** The census's cheap planar sweeps stop doing work the question already pays for. This is not a ranking reason.

## Defects off the question (to file under `work/embed/`)

1. **The question spells one decision three ways.** The decision is "a piece of one solid within the band of a piece it does not meet". Beside a shared cell, Zero and in band alike, it is `Sliver{near}` (`part_distance::ask`). For faces that share nothing it is `BandGap` in band and `Crosses(Coincidence)` at Zero. `[tolerance.recourse]` (i) and (iv) give one story to one decision. Separately, `EngineRefusal::Sliver`'s doc says the enclosure sits "WHOLLY inside the ambiguity band", yet the part ask raises it at 1e-11, which is a Zero at ε 1e-9. Confidence: likely.
2. **The census raises several findings for one untied touch** (`UnrecordedContact` plus `BoundaryCrossesItselfUndecided`, as on the L body). A retires this inside one solid. Check whether it also happens between solids. Confidence: unsure.

## Assumptions and claims I did not check

- I did not read the gate branch (`embedgate/*`), so I cannot confirm the finish's order of findings on it.
- I assumed one solid never spans two `⊔` arrivals, so that the census's `record_at_rest` never fires inside one solid. The `⊔` does not merge solids, and the at-rest paragraph says that inside one arrival the census "decides nothing and reads nothing". Confidence: likely.
- I built and ran nothing.
- PR 9619 is independent of this: it changes what the question reads, not who reads it.
