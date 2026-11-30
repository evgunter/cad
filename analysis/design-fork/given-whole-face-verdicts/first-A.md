## For Ev

**Recommendation (likely).** A fold step should be handed the *act* the pairwise pass decided, not a bare class. The pass decides each act in full: the record the faces end up on, and every face that moves onto it, each one read against that record over its own extent. The step performs those acts on fragments of those faces and decides nothing. A step that would act on a face no carried verdict was read over is a kernel defect and fails loud. The three sentences of PR 7634 stay as they are, and this case argues for keeping the middle one. What changes is the DM4 sentence in `crates/editor-core/REFERENCES.md`: the pass decides per *set of faces the union leaves on one record*, not per pair. That needs your sign-off.

**Terms.**
- **Record:** a face's surface record. Two faces glued as "one carrier" end up on one record, and the faces that move onto it are re-charted (`one_record`).
- **Census:** the key-only rule that picks which side's record is kept: the side whose record is also worn by a face outside the glue, else operand A's.
- **Given pair:** a pair a fold step is handed rather than decides itself (`GivenDecision::Rest/Continuation`). Today it carries its class and nothing else.
- **Grown face:** an accumulation face that an earlier step merged, so it holds more than one member face.

**Premise check.**
- *The flow is as described (sure).* `given_pairs` routes a judged verdict to every accumulation face whose lineage holds the judged face. `given_verdicts` puts the pair into the one-carrier set without reading it. Lineage grows through the merges in each step's naming. `tool_parts` does the same with face–face contact records: two planar faces in one record are taken to be one plane, opposed, and nothing is read.
- *Correction 1 (likely): the grown part does not reach the lump.* The lump keeps one copy only where the two faces overlap, and that region lies inside the joining member's judged face. That face was read over. The unread use is elsewhere.
- *Where the unread use is (likely).* It is the record move, which treats a whole face as lying on another carrier. For a given pair, the step recomputes the census over its own bodies: `GluedPair::census` passes no kept side for a given pair. If the census keeps the joining member's record, the *grown accumulation face* moves onto it, and nothing ever read that face. The ratified `[topo.one-record.token]` already forbids this: "the verdict is read once, over the decided faces and every moved face". So the code breaks ratified text. It is not a gap in it.
- *Correction 2 (likely): extent is half the problem; the record is the other half.* A merged face wears a single record, which can be any of its members' records. Suppose X and Y merged onto Y's record, and the pass judged X against Z. The step then glues Z to F, the merged face, on Y's carrier, a pair nobody read. That is a chain of two in-band verdicts, which can add up to more than the band. The lineage doc in `nary.rs` says "a superset is harmless: a verdict decides a carrier pair". That sentence is the false premise. A verdict is about two carriers *over a region*, and it is about *those two records*.
- *Can a wrong body come out? (likely not; unbuilt).* The act certifies each moved boundary on the kept chart at the write gate. Suppose a grown face lands 50ε off. The union then refuses with `OneRecordUncertified`, typed as a kernel defect, and in some member orders only. DESIGN `[operations.operators]` says "an order that refuses where another builds is a kernel defect". So the outcome is a misattributed, order-dependent refusal, not silent wrong geometry. I have not checked curved faces, where the boundary is certified but the interior is not.

**Worked case (reading, not run).**
- **Member A:** a slab whose top X is 1×1 at the origin.
- **Member B:** sits beside A, its top Y exactly coplanar with X and running out to 100.
- **Member C:** a block resting on X. Its bottom Z is tilted 0.5ε per unit and has a second foot on the same record.
- **The pass:** judges X and Z one carrier at reach about 1, which is correct.
- **Step 1 (A ∪ B):** merges X and Y into F, 100 long, on X's record.
- **Step 2 (joining C):** is given (F, Z) as Rest. The census keeps Z's record, because C's other foot also wears it, and moves F. F's far end lands 50ε off where it was.
- **The fix:** keep X's record and move Z. That is correct within ε, and the pass's verdict covers it.

**The answers, as final states.**

**(R) The pass decides the act; the fold carries it (recommended).**
- *What is carried:* a one-carrier verdict becomes a whole-face value with private fields and one mint, the glue door's reading. It holds:
  - its two records;
  - the faces it was read over;
  - its relation and margin.
  
  The record act and the lump take that value and check by keys that they touch only fragments of those faces and only those records. A given tangency carries the span along its line that it was read over, in the same way.
- *What the pass does in the n-ary door:*
  1. It finds each set of member faces the union will leave on one record: the closure of its one-carrier verdicts.
  2. It picks that set's kept record.
  3. It reads every other face of the set against the kept record, over that face. This is the "used over" extent of the consumed-extent bullet: the face that moves, not a ball around both faces.
- *What a step does:* it moves the faces the pass named onto the record the pass named. It recomputes no census and reads no carrier. DM4's "decides no carrier pair again" stays true, and now it is sound.
- *Which record is kept:* DESIGN lets written order pick the description a glued face keeps. I lean (unsure) to *the earliest-listed member's record among those every face of the set reads Zero against*. Then the set refuses only where no member's record holds all its faces, which is the same in every order. The other choice is always the earliest-listed record. That is simpler, but on an ε-chain it refuses in some orders and builds in others.
- *What it leaves possible:* nothing acts over a face that was not read. A step that would do so has no value to act with.
- *Reversible:* yes. It is a tightening.

**(S) No merging inside the fold; merge once at the end.**
- No accumulation face grows, so a given verdict only ever reaches fragments of the faces it was judged on. This fixes the extent half.
- It leaves the record half open: an earlier glue can already have moved X onto W's record, and the chain returns. It also changes what each step outputs.
- Not recommended on its own. It is compatible with (R).

**(T) Each step reads, over what it acts on, the given pairs it acts beyond.**
- This is honest locally. But it retires DM4's rule, and step refusals become order-dependent, which DESIGN `[operations.operators]` calls a defect.
- It is the shape you adopted the n-ary door to avoid (PR 5737).

**Ratified text.**
- **PR 7634's three sentences:** keep all three. Keep the middle sentence ("A verdict used over more or less reads the extent it is used over"): it is the clause the given path breaks. Sentence 3 already says a carried verdict used over different extents holds its region. Today `GivenDecision` holds neither a region nor a lever, only a class.
- **`[topo.one-record.token]`:** unchanged. (R) makes the code obey it.
- **DM4 (`REFERENCES.md`, "The node"):**
  - *Today:* "every coincidence between two members is judged once, pairwise, before the fold; the fold reads those verdicts through each face's member parents and decides no carrier pair again".
  - *Would become:* the pass also decides, for each set of member faces the union leaves on one record, the record kept, and it reads every face that moves onto it. The fold carries those acts.
  - *Provenance:* agent-written, commit `613d0b56dc`, FORK-S4U round 3. You approved it on PR 4323 ("sounds good!").
  - This is a change to a ratified decision, so it is yours.
- **FORK-DM4** (`INTENT-STAGE3-SPEC.md`) is about naming members, not about fold steps. The rule cited is DM4 in REFERENCES.md.

**Confidence.**
- Recommendation: likely.
- That the flow is as described: sure.
- That the record move, not the lump, is the unread use: likely.
- That no silently wrong body comes out on planar faces: likely, unbuilt.
- Which record to keep: unsure.

## For the orchestrator

- **Nothing was built or run.** The worked case rests on these, read and not exercised:
  - the census keeping B for a given pair: `glue::GlueCensus::of` with `kept: None` from `GluedPair::census`;
  - the act certifying moved boundaries: `ops.rs` `of_result`/`act`, `OneRecordUncertified`.
  
  A probe that builds it is the cheapest check.
- **The brief's lump framing:** the lump's region is the overlap, inside the judged joining face. `recl` and `vtxfac` read `glued_relation` at contacts found by geometry, so they are local too. The whole-face use is `one_record`'s move.
- **Off-question, likely defect (unverified):** `Body::one_record_across` (`SmoothAcross`) moves `moved_closure(self, &[moving])`. The verdict (`dihedral_across` → `edge_wedge_read`) was read over the edge's two faces only, which also breaks `[topo.one-record.token]`. Worth an issue under the same program after checking `edge_wedge_read`'s extent.
- **Off-question, related:** the pair boolean's own census can pick the side whose face is large to move, by keys alone. `glue_extent` then reads that large face and refuses something that keeping the other record would build. Same root: which side moves should be decided with the reading, not by a key census after it. (R)'s choice of kept record is where this belongs.
- **Not checked:**
  - whether `merge_coplanar_faces` at each step's output decides continuation merges between members on its own margins. If it does, that is a second place a step decides, outside DM4.
  - the editor's replay, the census and the split's per-vertex rule, for the same shape.
- **`tool_parts`:** same defect, same remedy. Its contact record is a verdict whose region is the two whole faces at ⊔ time.
- **Sentence 2's middle clause:** this case is evidence for it. If the earlier strike/keep question is still open with Ev, this is the concrete reader it covers.
