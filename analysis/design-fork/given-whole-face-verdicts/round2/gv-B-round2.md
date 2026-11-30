## For Ev

**Position now (likely).** The missing readings are taken at the n-ary door, before the fold, over sets of member faces. I recommended reading them in the fold step; I withdraw that. Within a set, each face is read against one kept record, over that face. The kept record is the earliest listed member's that every other face of the set reads Zero against. A set no member's record holds refuses, in every order. One point is left for you: whether a plate with blocks at +0.9 and −0.9 of the band builds.

**Terms.** *Record*: a surface description worn by faces. *Set*: the member faces the pairwise one-carrier verdicts chain together, which the union leaves on one record. *Kept record*: the one they end on; a face that takes it is *moved*. *Band*: at ε = 1e-9, up to ε is Zero and ε to 10ε is undecided and refuses.

**1. Where the readings are taken: at the door. What moved me.**
- *The test:* DESIGN `[operations.operators]`: "the written order decides only which description a glued face keeps and which fold step a refusal names, and an order that refuses where another builds is a kernel defect." It is agent-written (commit `679b4abbf7`, 2026-10-22, the PR you answered "it looks good!!"). Your own words on PR 4323 asked for tests that behaviour stays order independent.
- *The body:* the three slabs I ran (tilted C, level A, level B 100 long). Under my step reading, order A, C, B builds one top face, and order C, A, B reads C's record against B's as apart, so it refuses or leaves two top faces. That is the defect the sentence names. My answer fails it.
- *My own argument, answered.* I said the door would have to predict which faces each step moves. It does not: it fixes one record per set and reads every face of the set whole, so any fragment a step moves is covered, whatever survives. The step's check is by keys.
- *What I misread.* DM4 lets fold order decide which step's row records a three-member coincidence. It does not let order decide whether the union builds.
- *A step's own reading does judge a piece at its own extent* where the accumulation face is a fragment. That purpose is in a designer's words, approved with "sounds good!", not yours; but it is the same order rule, so it stands with it.
- *What remains of my point:* the set's record must be in the body at the first step that glues two of its faces, and it can be a later member's. The door has to hand it over; see the orchestrator section.

**2. Star or every pair, and which record is kept.**

Run on this branch, today's code, all six member orders each:
- Plate with blocks at +0.4 and −0.4: builds in all six, on the first listed member's record. With a block first, the other block's face moves 0.8ε onto a record it was never read against.
- Plate with blocks at +0.9 and −0.9: refuses in all six, undecided at 1.8ε. The read that refuses is one block's corner against the other block's plane, at a place that block never reaches.
- The three-box chain (tops at 0, 0.9, 1.8 of the band): refuses in all six. One report expected an order that builds; none does.

What each rule does to the ±0.9 plate:

| rule | plate first | a block first | passes the order sentence |
|---|---|---|---|
| every pair | refuses (blocks 1.8ε apart) | refuses | yes |
| star, earliest listed kept | builds | refuses | **no** |
| star, earliest listed that holds every face | builds on the plate's record | builds on the plate's record | yes |

- The order sentence removes the middle row. It does not separate the other two.
- *What separates them:* your ruling on PR 5737, written into `[tolerance.epsilon]`: "tolerance.epsilon should meter an angle in whatever way is required to make all geometry correct to within epsilon". On the plate's record every block face moves 0.9ε. The geometry is correct to within ε, and every-pair refuses it.
- Two faces that are never read against each other are sound on one record when each was read against that record. If the two meet, the pass has judged them already: undecided refuses the union, and a set holding a pair the pass decided apart refuses too.
- *Read over which extent:* the face that moves, not a ball round both faces. A small block tilted 0.5ε per unit on a plate 100 long moves 0.5ε; the ball of both reads 25ε and refuses. This is the tilt you questioned on PR 5737.
- So: **star, read over each moved face, kept = the earliest listed that holds every face.** Likely. If you would rather the ±0.9 plate refuse, every-pair is the rule and everything else here stands.

**3. PR 7634, sentence 2, the middle clause: replace it (likely).**
- *The test:* a Zero read over a whole face and used over a piece of it. Under the answer above that is every step: the door reads whole member faces and steps move fragments.
- The clause as written says such a use "reads the extent it is used over", the piece. That is the reading DM4 exists to prevent. The other two reports keep the clause because it condemns a Zero used over *more*. It does; it also condemns this.
- There are four cases. A Zero over less and a definite sign over more are sound. A Zero over more and a definite sign over less are not. The clause is right on two and wrong or unclear on two. The replacement is right on all four:
  > A Zero stands over any part of the extent it was read over, and a definite sign over any extent that holds the one it was read over; a verdict used otherwise reads the extent it is used over.
- Order of preference: replace, keep, strike. Sentences 1 and 3 stand in every answer.

**4. The token clause, and the merge's run: yes to both.**
- *The merge has the same defect (sure; read and run).* `merge_coplanar_faces` reads each adjacent pair over the ball of its own two faces, groups the pairs that continue, and `one_record_of_run` moves every record of the group onto one, on a token it writes out itself. No record is read against the kept one.
- *Run:* one prism with three adjacent walls, each tilted a little more than the last. At 0.3ε per unit it merges the three into one face, the far corner 0.90ε off the kept record. At 0.7ε per unit each pair still reads Zero and the merge ends in `OneRecordUncertified`, the refusal the README calls a kernel defect, at 1.05ε.
- *The property:* a token can be built today with no reading of its two records over the faces it moves, at two sites I checked (the fold's given pair, the merge's run). Another report names a third, the half revolve; I did not check it.
- So `[topo.one-record.token]` gains: "A token is minted only from a reading of the kept record against each record it retires, over the faces it moves, so two verdicts never compose into one neither decided." That is DESIGN `[coincidence.door]`'s "moves only the faces it was read over", stated at the type. The merge's run then gets the set's remedy: a star against its kept record.

**Ratified text that changes, in this position.**
- **DM4, "One verdict per carrier pair"** (`crates/editor-core/REFERENCES.md`), replacing its last two sentences:
  > The pass's one-carrier verdicts chain member faces into sets, and the union leaves each set on one record. Before the fold the door picks each set's record, the earliest listed member's that every other face of the set reads Zero against over that face. A set no member's record holds, or one holding a pair the pass decided apart, refuses the union in every member order. The fold moves fragments of a set's faces onto its record and decides no carrier pair, so a piece is never judged at its own extent.
- **DM4, "The node"**: "a glue keeps the earlier listed member's description" becomes "the earliest listed member's description that holds every face it is glued to".
- **`[topo.one-record.kept]`**: for the n-ary operators the kept record is chosen by those readings, not by the census of keys.
- **`[topo.one-record.token]`** as in 4, and the middle clause as in 3.

**Still different, each with its test.**
- *Star against every pair:* the ±0.9 plate. One report builds it, as I do; one refuses it.
- *The extent of a set reading:* the small tilted block on the long plate. Moved face against ball of both.
- *The middle clause:* the Zero used over a piece.

**Confidence.** Readings at the door: likely. Star with the earliest record that holds every face: likely. Replacing the clause: likely. The merge's defect: sure. The token sentence: likely. How the set's record reaches the first step that needs it: unsure.

## For the orchestrator

**Runs.** Added to my copy of the probe, same build as before (debug, `Tol::witness()`, my own target directory): `plate <up> <down>`, `chain`, `merge <a> <len3>`. The path is in my reply. Not run: any of the proposed rules; they are not built.
- `plate 0.9 0.9`: four orders refuse `Escalated`, `Coincidence(VertexOnFace, Spent(Rest))`, margin ±1.8ε; the two with both blocks ahead of the plate refuse `Escalated`, `Containment`, `bool_contact_edge`, at 1.44ε and 1.08ε.
- `plate 0.4 0.4`: all six build, tier 3 passes, horizontal records at 0, +0.4 or −0.4 as the first listed member's.
- `chain`: all six refuse `Escalated`, `VertexOnFace`, 1.8ε.
- `merge 0.7 1`: `OneRecordUncertified`, `carrier_on_surface_2` at 1.05ε. `merge 0.3 1`: Ok, 8 faces to 6, worst stand-off 0.90ε, tier 3 passes. `merge 0.05 1`: Ok, 0.15ε. `merge 0.3 20`: refused at the pair read (`Neighbours(Parallel)`, 4.58ε), as it should be.

**5. What the unit builds now, needed by every final state on the table.**
- *The verdict's fields, private:* the kept record and the other record; the relation; the faces it was read over, by key; the region it was read over, as read (so the type does not fix moved-face against ball-of-both); the margin. A structural verdict (one description) holds everywhere.
- *One mint:* the carrier-pair door, taking the faces. No constructor that takes a relation.
- *Actors take a use, not a relation:* `fan::meeting`, `tables::{surviving_copy, lump_keeps_one, eq15_3_lump}` and whatever else reads `Coincident::Glued(CarrierRelation)`. The use is the verdict checked against the records the faces wear and the faces acted on.
- *The token is minted only from a use.* `OneRecord::minted`'s bare arguments and the struct literal in `one_record_of_run` go. The pair boolean's decided path converts fully now.
- *A lineage of records beside the lineage of area:* which member's record each accumulation record is. Every final state needs it to tell a covered use from a miss.
- *`GivenDecision::{Rest, Continuation}` carry the pass's verdict value*, not a bare class.
- *What cannot close before the answer:* the fold's given pair on a record no verdict read, and the merge's run. Refusing them now would refuse three flush bricks in a row. Leave them on one named crate-private mint with no reading, used at exactly those sites and counted by a gate, which the answer deletes. The corner's arm type is independent and proceeds.

**How the set's record reaches the steps (unsure; not checked in code).** The cheapest shape I see: the door moves each member's set faces onto the set's record in member space, by the ordinary act on a token from its reading, before the fold. Every step then meets those pairs as one description, proved at the first rung with nothing measured (DESIGN `[coincidence.booleans]`), and the far-corner vertex read stops firing on them. Open under it: whether the pass's rows, read on the members as given, stay the union's rows; a subtract's turned members; the unproven-coincidence lint, which must see the set's readings as its rows.

**Other notes.**
- The far-corner vertex read (`bool_vertex_face_side` under a spent declaration) is what makes today's refusals order-free on the plate and the chain. It is not a guard anyone designed for this, and it reads a carrier where its face is not.
- The step's own merge (`merge_coplanar_faces_unjoined`) reads adjacent pairs on distinct records at the step's extent. That is a step deciding a carrier pair on pieces, outside DM4 today. Not run.
- `[topo.one-record.kept]`'s change is a design choice and waits for Ev with DM4.
- Provenance of the order sentence: commit and fork log only; I did not read the PR thread.
