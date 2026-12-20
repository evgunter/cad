# Designer report (lane B): one number, read by the census and by the embedding question

## Recommendation (likely)

**Inside one solid, only the embedding question searches for a meeting nothing states. The census there confirms what is stated and searches nothing. Between solids the census stays the one reader.**

Terms:
- A **tie** is a meeting the body states: a shared edge or vertex, a shared point key, or a contact record (`[topology.tiers]`).
- **Discovery** is the search for a meeting no tie states.
- **Confirmation** is the reading of a stated tie: that it is Zero, and that the material lies on legal sides of it.

The reason is an asymmetry in what breaks without each reading:
- The question cannot drop its part ask. A certified pair of cells "answers for no part of a boundary" (`[topology.tiers]`), so the three distances are part of its proof on every surface kind.
- The census loses nothing by dropping its in-solid discovery. For a pair with no tie, the gate may not accept a Zero ("the gate never infers one"), so the census's three arms collapse to the question's two: clear, or refuse. The Zero arm survives exactly where a tie is stated, and that is confirmation, which the finish already runs (`census::confirm_only` in `AtRestBody::validate`).

So the census's in-solid sweeps are a second, plane-only spelling of a promise the question has to keep anyway.

## Premise check

1. **The duplication is wider than the two passes named.** `pair_vertex_face` and `ef_overlap_lane` are two of seven sweeps (vertex-vertex, vertex-edge, edge-edge and the curved twins are the others), plus `sweep_same_solid_tangent_lines`, `sweep_edge_in_curved_face` and `sweep_self_touch_points`. Each of them, run on two cells of one solid, reads "pieces that do not meet are more than K·ε apart", which `[topology.tiers]` gives to the question. It is also not only beside a shared cell: two non-adjacent faces of one solid are read twice in the same way. The row is evidence of a gate with two searchers, not of two misplaced passes. (sure, from the census module doc and `sweep_vertex_face`, which skips only `f.boundary.contains(&vk)`)

2. **On main neither reading runs in the finish.** (sure)
   - `AtRestBody::validate` runs tier 3, then `census::confirm_only`, then `census::unbacked`. It runs no discovering census and no embedding question.
   - `clearance::embedded` is called only from rows.
   - The discovering census runs in `validate_assembled` (the `⊔` gate) and in the standalone door `validate_pseudomanifold` / `census_at_rest`.
   - So "at the finish the census's refusal is reported first" describes the measurement probe, not a gate.

3. **Two programs plan to build the same search into `finish`.** (sure they overlap; I did not read either plan file in full)
   - HELDRECORDS step 5 (`work/heldrecords/the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`) runs `census_and_certify` in the finish. Its variant (ii) is exactly the in-solid findings.
   - EMBEDGATE has the finish ask the question per solid.
   - This fork decides which of the two is built.

4. **The census's reading of these bodies is the wrong fact, not just a second spelling.** (likely)
   - `[topology.census]` ends: "Near what two cells share, every pair is within the band whatever its angle. That neighbourhood is not a coincidence, and its extent is not a number the census reads."
   - On L, vertex 5v1 stands 1e-11 over `P` because `S` leaves `P` at a sine of 5e-5 and its arm ends 2e-7 out. That is the extent of that neighbourhood.
   - The census reports it as a contact wanting a record. A record would state that two interiors meet at a point. Nothing meets: the wedge is 1e-11 thick there and thinner nearer the edge.
   - The question's reading (a part off what they share, inside the band) is the true description.

## Ratified text I would change

`[topology.tiers]`' finished-body paragraph already says this in spirit: "tier 3′ confirms each record and reads the sides at every tie … the injectivity question reads each tie … and examines everything else of both faces." The older clauses still state an unscoped census. The newer text is the redesign, so the older gives way:

- **`[topology.tiers]` item 4** ("a global coincidence census, and certification … in both directions"): the search direction is the census's between solids and the question's inside one.
- **`[topology.census]`**: add the scope. The Zero arm ("a census Zero no record backs is that op's defect") then holds between solids. Inside a solid, a pair with no tie is read by the question, and a tie by confirmation.
- **`[topology.records]`** ("Inside one op's result it is that op's defect, refused typed"), and `crates/topo/README.md` D1 (iii) and its "At rest, certification runs both ways" paragraph: split in-solid from between-result-solids.

Provenance:
- The finished-body text is PR 7068. Ev's own words were on the bundle type; fork-log row 287 has "between solids the census is the one reader" as both designers' agreed state.
- The three distances are PR 7673: agent text, approved by Ev with "looks good!".
- `[topology.census]` is agent text from the near-tangent fork (2026-10-09, `ea68daa2372`), moved on 2026-10-17. I did not find Ev's words on its scope.
- The checkout may be shallow, so these are weighed as approved in passing.

## The answers as final states

**A. One searcher per scope (recommended).**
- Makes true: every meeting inside a solid is either a stated tie, confirmed by the census with its sides read, or the question's to clear or refuse. There is one refusal kind for an unstated in-solid nearness, on every surface kind. The three-arm number still exists; its Zero arm is reachable only through a tie.
- Makes impossible: a body refused by kind (plane L today, where the curved revolved notch passes the census unread). Two refusals at one place. A recourse that invites a false record.
- Census in-solid sweeps: they stop running on pairs of one solid. `sweep_self_touch_points`, `edge_in_own_face` and the tangent-line reading remain as the side readings of stated ties, driven from records and point keys, never from a sweep.
- `UnrecordedContact` remains a between-solids finding. `BoundaryCrossesItself*` inside a solid is the question's `Crosses`.
- The standalone tier-3′ door and `finish` become one composition: tier 3, the question per solid, confirmation, the census between solids.
- HELDRECORDS variant (ii) is not built. Its op rows (a subtract that leaves a vertex on its own face unrecorded, the fold on one line, the bridged rods) keep the same cure, the op writing its record, and surface as the question's refusal.
- Reversible: yes. The sweeps are scoped by a solid test, not deleted as readers.

**B. The census owns the pair inside a solid and the question defers where the census reads (plane faces).**
- Lost because it is a rule by surface kind.
- The question still needs the part's clearance for its own proof, so it would rest on another reader's verdict.
- The census's contact reading is the wrong fact here (premise 4).

**C. The census grows to every kind and owns in-solid discovery (the HELDRECORDS flip); the question keeps only the walk.**
- Lost because the three distances exist only because the walk cannot ask distance beside what meets. They are the question's premises. Moving them makes the question's certificate depend on a census run it cannot see.
- `[topology.tiers]` says the facts are "of the two faces", read by the question.
- The census's in-solid curved reach is by its own doc "genuinely undetected". The measured flip refuses 89 rows, mostly on missing curved lanes the engine already has.

**D. One reader function, two askers.**
- A shared primitive for "least distance from a cell to a face as trimmed" is right, and confirmation of a tie should read the question's primitive.
- As the whole answer it lost: the gate still decides one pair twice and reports twice.
- It is a consequence of A, not an alternative to it.

**E. Leave both, fix the order.**
- Coherent only as "two instruments must agree", which nothing checks.
- It keeps the false contact reading and the plane-only asymmetry.

**F. One engine for every pair, between solids too (the census becomes bookkeeping over the clearance engine's readings).**
- This is the limit A points at, and A does not close it off.
- Not recommended now. Between solids the consumer needs more than clear-or-not: a signed gap, interference, the highest-dimensional cell pair to record. That is a different number, and no evidence here asks for it.

## Worked example (L, ε 1e-9, band 1e-8)

- Today, through the probe: the census says `UnrecordedContact VertexOnFace{5v1, P}` at margin −1e-11, plus an overlap and two `Undecided`. The question says `Sliver{NearPart{shared Edge 1v1, stranger Edge 4v1}}`.
- Under A:
  - The census reads nothing between `S` and `P`: one solid, no record.
  - The question refuses once: stranger edge 4v1 of `S` is within the band of `P` beside edge 1v1. The recourse is the model's (lengthen the arm past band/sine, or open the angle).
  - Had an op stated a tie there, the stranger would meet what they share and would no longer be a part. The census would confirm the record's Zero and read its sides.
- "L clear" is `Embedded` either way.

## The one detail that needs a rule

For a pair with no tie, the question has two arms. `[topology.census]`'s distinction between an in-band reading (the model's lever) and a Zero no tie states (the op's defect) is still worth telling the reader. `[verdicts]` permits asking which part of the band a length lies in.

I would carry it in the question's one refusal, not as a second kind: where the gap's upper end is decided at most ε, the words say "meets with nothing stating it". This is cheap to reverse, so it is the orchestrator's call, not Ev's.

Today `NearPart::length` is an upper bound that stops refining once inside the band. On L it reads about 1e-8 where the truth is 1e-11, so it cannot say which arm. That is a row.

## Confidence on load-bearing claims

- The finish on main runs neither search: **sure**.
- Every in-solid census sweep reads a promise `[topology.tiers]` assigns to the question: **likely** from the docs and code; not measured.
- The question refuses every in-solid configuration the census's sweeps find: **unsure**. Candidates to test: coincident vertices with no point key, a vertex on an edge, collinear edges, the "shared bounds" slit and pinch that `ee_collinear_lane` exempts.
- The side readings can be driven from ties alone: **unsure**. `sweep_self_touch_points` backs touches "on position alone" today.

## What the orchestrator needs

**Measure before the PR claims parity.** Run `clearance::embedded` per solid over the census's own in-solid rows (the `census/self_touch.rs` bodies, the slit, pinch and keel rows, HELDRECORDS's cause list). Any body the census finds and the question clears is a P0 on the question and blocks A's landing. It does not change the ranking.

**Feasibility, apart from the ranking.** A lands with the gate asking the question, not before. Removing the sweeps from `validate_pseudomanifold` earlier would leave plane self-touches unread at that door. A also needs the question to read a recorded tie as a shared cell. `a-pair-whose-faces-meet-only-at-a-recorded-contact-is-asked-no-distance-beside-it` (P2) becomes a blocker: `embedded` takes `Geometric` and no records, and `Shared::of` reads keys alone.

**Errors in the brief.**
- Premise 2 above.
- `work/embed/plan.md` does not exist on main.
- The row's first measurement quotes margins of 5e-12 and the re-measure −1e-11. These are different arms; this is not a contradiction.

**Assumed.**
- The current DESIGN text governs in-solid records (ties are read), not the earlier "refuse for now" answer on PR 7068.
- I did not build on PR 9619. A is indifferent to it: a head or a rest is the question's either way.

**Off the question, to file.**
- `NearPart::length` does not decide which part of the band (above).
- `Built`'s doc and the HELDRECORDS flip row state the census as the finish's future searcher. They need a note once this is decided.
- The census module doc's "Discovered within one solid" list should be restated as tie readings under A.

**For the `[ev]` PR.** One question: "Inside one solid, is the embedding question the only search for a meeting nothing states, with the census confirming ties there and searching only between solids?" The principle is one source of truth (`[topology.tiers]`: "settles, once for every reader"), together with `[topology.census]`'s own last sentence.
