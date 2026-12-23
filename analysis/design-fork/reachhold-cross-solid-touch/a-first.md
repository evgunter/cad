# Designer A — two solids of one body that touch at a curved face

## Recommendation (likely)

**Whether two faces meet anywhere the body does not state has one reader, whoever's faces they are: the embedding question's reading of a face pair around its ties. Tier 3′ confirms each tie and reads its sides, as it does inside a solid. What a meeting elsewhere *means* belongs to whoever asked.** Arm 1 of `census::sweep_cross_solid_backstop` goes; it is not grown.

Reason: the brief's sentence ("meet only where the body states it, on which sides, and nowhere else") is word for word the division Ev already approved inside one solid (PR 8574 ties; PR 9621 one search). The hard part of the row's 2026-10-27 finding, "separation off a neighbourhood of each recorded touch", is the problem PR 7673 solved for faces that share a cell (heads and rests, three distances, order of contact). A census arm that accounts for a curved pair's whole meeting would be a second copy of that walk and of every tie reading, kept in step by hand.

Terms.
- **Tie**: a meeting the body states. Inside a solid: a shared edge or vertex, a shared point key, a contact record. Between two solids only the last two exist.
- **The question**: `topo::clearance::embedded`'s reading of a pair of faces: certified to meet only on what they share, shown to cross (`SideChange`), within ε with no tie (`Crossing::Coincidence`), or refused typed.
- **Group**: the solids of one op's result or one copy (README preamble's word).
- **Band**: K·ε.

## Premise check

1. **"Always refuses, recorded or not" is not quite what the tree does.** Arm 1 skips a pair *named* by a face–face record (`declared.faces`), a planar face bridged by a vertex–face record (`vf_deferred`), and same-carrier opposed pairs. So a ball resting on a brick at its pole passes 3′ today, on the deferral that `work/censusread/a-vf-record-defers-a-whole-curved-face-pair-at-the-backstop.md` argues is unsound. What refuses is the recorded pair's *neighbours* (the rod's wall against the plate face it meets only at a recorded edge–edge point) and every pair through a shared point key. So the tree holds both failures at once: valid bodies refused, and a whole pair excused on one vertex.
2. **The issue is evidence of a missing concept, not a missing lane.** Between two solids the census has no notion of "these two faces meet here by statement; examine the rest". It has only "prove apart" or "defer the pair". A record is treated as a licence about a face pair, which it is not (the row, 2026-12-14: records "name edges, not face pairs or placements"). Inside a solid that concept exists: the tie.
3. **The split "census between solids, question within" was never weighed for this case.** PR 9621's body lists "one engine for every pair, between solids too" as not closed off, giving as the difference that between solids the consumer needs more than clear or refuse. That is true only where the census is the *deciding* operation (a `⊔`). Inside one op's result every unstated meeting refuses, so clear-or-refuse is all the gate needs.
4. `contact_verify.rs` is at `crates/topo/src/boolean/contact_verify.rs`, not `crates/topo/src/`.

## The design, as a final state

**1. Every tie between two solids is confirmed and sided by tier 3′, and its facts are kept in the verdict** (where it lies; how the sheets leave it). This is `the-gate-reads-a-confirmed-contact-record-as-a-tie`'s item 1 with "of a solid against itself" removed. A record is a tie of its two cells and of nothing else: it never excuses a face pair. `vf_deferred` and the `declared.faces` skip retire.

**2. Every pair of faces of two solids in one group, within box reach, is asked the question with those ties as what the faces share.** Three cases, all existing readings:
- no tie on either face's closure: pieces that do not meet, more than the band apart (the walk's root readings are the separations arm 1 uses today: box gap, turned directions, `depth_gap`; then it subdivides, which the two residue rows `census-arm-1-reads-directions-from-the-pairs-own-faces-only` and `…cannot-part-coplanar-faces…` need);
- a tie at a point key, or along recorded edges: read as a shared vertex or shared edge, angle from tier 3′'s kept facts, the three distances for the rest;
- a tie in a face's interior (vertex on face, edge in face, a tangent point or line of two faces): the body's tangency, order two, the relative curvature from the tie's facts.

**3. The solid-pair question stays a separate fact**: is one solid inside the other's material with no boundary meeting. `clearance::buried` already states its premise ("asked of two sides whose faces the sweep has certified apart"). With ties it extends soundly: a connected shell that holds a tie read Rest is outside the other's material beside it and can change side only at another tie, so it is outside; a shell with no tie gets the one-vertex probe. Arm 2 and `buried` are two spellings of this; one should remain.

**4. The verdicts.**

| the question's answer | inside one group, solids from one piece | made cells against another piece of an assembly (PR 7068 d.3) | at a `⊔` |
|---|---|---|---|
| meets only at ties, each Rest | passes | passes | nothing to say |
| a tie whose sides read overlapping | refuses, interference, naming the tie | new interference finding | finding |
| shown to cross elsewhere | refuses, naming faces and place | new interference finding, no refusal | interference finding |
| within ε, no tie | refuses `UnrecordedContact`, naming the two faces and the place | the op's defect: refuses | the census decides and records it |
| in the band, no tie | refuses, sliver | same | same |
| cannot tell (tie kind with no reading, order ≥ 3, budget) | refuses typed, naming the faces and the reading it lacks | same | same |

`CensusUndecidable { MayOverlap }` / `CurvedWithinReach` leaves this arm: "cannot tell" is the question's typed refusal, one family, one recourse.

**5. Which pairs are asked is PR 7068 decision 3, unchanged.** Carried-unchanged cells of two different operand pieces are not read. The embedding fact of a face pair found unchanged in a finished operand is carried (`[topology.tiers]`, "one fact per pair of faces"); that sentence then covers cross-solid pairs too, which is how "keep the meeting they arrived with" is implemented and what bounds the price.

### Worked example: the ball less an inside tube (row, 2026-12-14)
Two solids touching along the rim circle; one edge–edge record per rim arc.
- Today: five curved pairs refuse (arm 1), then the solid pair (arm 2). The records "license no deferral".
- Under the design: tier 3′ confirms each record (two arcs on one circle), reads the two wedges Rest and keeps the circle and the sheets' directions. Each cross-solid face pair on those arcs is read as sharing that edge; where a sheet of one leaves tangent to a sheet of the other, at order two. Everything else of both faces is examined and is past the band. Each shell holds a Rest tie, so neither is inside the other. `Ok`.
- The same body with the tube's wall also breaking the sphere elsewhere: the pair is shown to cross there; refused, naming the two faces and the place. A deferral to the records would have passed it.

The curved corner pinch (row, 2026-10-11) is the vertex case: two solids on one point key, sides from the solid pair's links at the point (`link::rest`), each face pair through `v` read as sharing a vertex.

## Ratified text this changes

- `[topology.tiers]`, finished-body paragraph: "asked of each solid against itself and never of two solids' faces". Written by commit `1734a9746b` (PR 7068). Ev's "1. yes" answered the agent-written sentence "Embedding is each solid's promise, not the whole body's"; "never pairs faces of two solids" is the orchestrator's means. **The principle survives**: a crossing inside a solid always refuses; between solids it is the asker's (a `⊔`'s overlap is only reported). What changes is the means: the reading is asked of two solids' faces, and only its consequence differs. Under CLAUDE.md's "a detail is the current means" this may not be a second decision, but the sentence says "never", so I would put it to Ev.
- `[topology.tiers]` item 4 ("between two solids the census's"), `[topology.census]` ("the census reads it between cells of two solids"), `[topology.records]` ("refused typed: by the census between two of its solids"), README C2's face-pair procedure and tier 3′ composition. Written by `001df0d011` (PR 9621), agent text; Ev's "ok, this sounds good!" answered the in-solid question, and the body said the between-solids engine was left open.
- README "A record licenses a coincidence, never a side" stays and gains its other half: nor a face pair.

## Alternatives, and why each lost

- **B. The census grows the reading (arm 1 accounts for the pair's meeting itself).** Makes the door census possible, but leaves two walks that each decide "these two faces meet only on what is stated", two sets of tie readings by kind (EMBEDGATE's seven `the-gate-has-no-tie-reading-for-…` rows built twice), and two refusal families for one fact. PR 9621 rejected this shape inside a solid ("the census grows to every surface kind"); the engine already calls `census::depth_gap` at a pair's root, so the overlap has begun. Reversible, but it is the state the in-solid ruling was written to leave.
- **C. Defer a pair to its records.** Unsound: the row's 2026-10-27 finding, and the vf-deferral row. It is what part of the tree does today.
- **D. Keep not searching between solids at an op's door.** Coherent only if `[topology.records]`' "never silently blessed" is dropped; interfering results ship (the door row's ZIP evidence: 12 of 16 wrong bodies).
- **E. One engine for everything, record confirmation and sides included.** Rejected on PR 9621 for a reason that still holds: the question would decide a fact over a cell again.
- **F. No cross-solid ties at all: a touch becomes shared topology.** Removes the class, but reverses the distinct-entities choice behind tier 3′ and `[topology.records]`. Not recommended; named for completeness. Point keys are its one accepted instance.

## One separable choice (lean R1, unsure)

- **R1.** Inside a group, *every* cross-solid pair goes to the question, line-bounded planar pairs included; the census's discovery sweeps run only where it is the deciding operation (between groups at a `⊔`) and as the confirm lanes. One rule on every surface kind; `UnrecordedContact` then names two faces and a place rather than the finer cell pair.
- **R2.** The exact sweeps keep line-bounded planar pairs inside a group; the question takes the rest. Jurisdiction stays split by surface kind, which PR 9621 named as a thing to make impossible, but the sweeps are exact, fast and name the owed record's cells.
Both are easy to reverse (a scope on which pairs the sweeps read). Same-carrier pairs are a further detail either way: by C2's identity lemma they meet exactly where their regions overlap, a 2-D reading that answers the whole pair; one reader should own it (the engine has `one_sphere`, the census has the conformal arm and `in_plane`). I did not weigh which.

## What the door census needs of the final state

1. **No deferral keyed on a record's existence** anywhere on the path: each cross-solid pair in reach is certified, structurally the same carrier, or refused.
2. **Every tie kind doors build between solids has both readings**: tier 3′'s confirm with sides, and the question's tie reading. A kind lacking either refuses typed, naming the kind, and the door census cannot switch on for doors that build it. The inventory is the measurement's job (see below).
3. **Doors record every touch they make.** Otherwise the refusal is correct and still blocks: HELDRECORDS' bridged rods, hanging pyramid, fold on one contact line.
4. **Scope by PR 7068 decision 3 and the carry**, so a `⊔`'s reported overlap is not re-raised (RESTFRONT's 2026-12-21 note asks what `finish` does with a cross-solid interference no `⊔` reported: under this design a bare graft is a group, so it refuses; a `⊔` is the only way to hold one).
5. **The verdict's findings between solids are all kept where the asker reports rather than refuses.** The injectivity walk stops at its first finding today; a fillet's interference finding and a `⊔` want every one.
6. **The meter refuses no valid result** over the corpus at three ε, and the price is known. Per PR 9621's table the question costs 3× to 5,000× the census on valid bodies. That is cost, not ranking, but large enough to say apart: it is feasible only with the root-level separations first and the per-pair carry.

## The pending measurement

The recommendation does not turn on the count. It turns on two things the measurement can show:
- **If refusing pairs remain that share no tie and are simply apart**, they argue for the design (the walk subdivides; arm 1 cannot) and change nothing.
- **Which tie kinds sit behind the touching pairs.** If most are point keys and edge–edge spans, the readings exist or are in review (PR 8650). If most are interior ties (vertex–face, edge–face, face–face tangent lines such as the two rods along a ruling), the door census waits on rows EMBEDGATE prices P1–P2/H each, and the sequencing changes, not the design.
- It would change my answer only if it showed touching pairs whose touch no cell pair can name (so no tie can exist); I found none in the row.

## Confidence
- Recommendation: likely.
- A per-pair deferral on a record is unsound: sure (row; vf row; code read).
- The engine can be asked of two solids' faces (`Side`, `Sweep::run`'s two sides, `buried`): likely; read, not run.
- The tie argument for containment (point 3): likely; reasoned by hand.
- Interior-tie readings resolve a one-sided tangent touch from tier 3′'s facts: unsure. `[topology.tiers]` says such a touch "never resolves" in the walk, so everything rests on the kept facts, and no built reading shows it for a face–face tie.
- R1 over R2: unsure.

## For the orchestrator
- Nothing was run or measured; all claims are from reading main `87e0a5610`.
- Not read: `injective.rs` beyond its use from `clearance.rs`, `rest_facts.rs`, `link.rs` bodies, PR 8574's and PR 8650's threads (I used the fork log's row 8574 and the unit file; I did not otherwise read `docs/DESIGN-FORK-LOG.md`, but that row surfaced in a grep, and it concerns a different, closed fork).
- Assumed: PR 8650 (record ties) and the point-key unit land roughly as their unit files say.
- Off the question:
  - README C2 lists a fourth way a curved cross-solid pair "clears" (reading each meeting's sides); the code of arm 1 has no such clear, as the README's own next sentence concedes. The list reads as built.
  - `DESIGN.md` has no `[open.self-contact]` any more (closed by PR 8574), but the brief and several `work/embedgate` rows still cite it.
  - Arm 2 and `clearance::buried` are two implementations of one argument; worth a row whichever way this fork goes.
- Memory: none used; the session's note folder was empty.

