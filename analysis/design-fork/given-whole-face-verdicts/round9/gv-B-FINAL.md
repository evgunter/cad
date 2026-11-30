## For Ev

**Decision (likely).** One rule for every act that leaves several surface records on one: an n-ary operator's sets, a union of two, the merge's run, the half revolve.
- Each face that would move, with the faces joined to it by an edge on the same record, is read against a candidate record, over that face.
- The kept record is the first candidate, in written order, that every such face reads Zero against. An undecided reading only rules a candidate out. If none holds, the act refuses, the same in every member order.
- An n-ary operator decides this at its door, before the fold, once per set. A fold step carries the decision, checks its acts against it by keys, and reads no carrier.

**Terms.** *Record*: a surface description faces wear. *Set*: the member faces that the pairwise "one carrier" verdicts chain together. *Kept*: the record a set ends on; a face that takes it *moves*. *Band*: at ε = 1e-9, a stand-off up to ε is Zero, and ε to 10ε is undecided.

**The defect.** A fold step is handed "one carrier" for two member faces and acts on it against whatever record the accumulated face now wears. After an earlier glue that can be a third member's record, which nobody read against the joining face. The merge composes pairs the same way.

**Worked bodies, run on this branch, today's code.**
- *Three slabs with flush tops:* C short and tilted 0.5ε per unit, A level, B level and 100 long. Of four member orders, two build, one ends in a refusal the README names a kernel defect, one panics (debug build). Under the rule A's record holds C and B, so every order builds the same body.
- *Two slabs:* a short one tilted 0.5ε per unit beside a level one L long gives one top face at L = 1, a refusal at L = 15, two top faces at L = 100. Under the rule, one top face at every L.

**Run and not run.** Run on today's code: the slabs; a plate with blocks at ±0.4 and ±0.9 of the band; a three-box chain; three walls through the merge; a tilted two-footed block on a plate; a solid with one cylinder surface on two records. The rule itself is not built: every "under the rule" above is worked by hand.

**What you are asked to change that you approved.**
- *DESIGN `[coincidence.booleans]`:* "(chosen by a fixed rule that reads keys, never values)". You answered "this looks good!" on PR 6511 (2026-11-12). The reason you were given: keeping the first-written operand's description made a peg glued into one segment of a two-segment bore build in one operand order and refuse in the other. Under the rule a record that does not hold is passed over, so the peg builds in both orders (by hand). Values still never choose between two descriptions that both hold.
- *Your own words, PR 5780:* "the principle here is basically 'well it's arbitrary and here are a bunch of bad ways to choose' and not 'yeah we definitely need to keep the first one' … i do think taking one carrier is simpler and fine".
- *DM4's "One verdict per carrier pair"* (agent text; your "sounds good!" on PR 4323) and the middle clause of PR 7634's second sentence.
- *The pair reading over a ball round both faces* is agent text. Your PR 5737 ruling, "meter an angle in whatever way is required to make all geometry correct to within epsilon", asks for the face that moves.

**Candidate order: written order alone.** Today's rule first tries the one record also worn by a face the act does not touch. That keeps a member's surface on one record where another member is listed first. It can be added later without making any body refuse, since it only reorders candidates.

**The whole-record clause: not in this question; a row of its own (likely).** The clause: when a record is retired, also read its other faces, far from the glue, against the kept record.
- *No need is shown.* The hazard is one solid's surface on two records within ε. The at-rest check does read such a pair of cylinders (by reading). On today's tree I could not build one with its axes in the undecided band: in ten poses the union refuses first.
- *It has a cost, on a body that builds today* (run): a two-footed block tilted 0.3ε per unit, one foot on a plate, the other 30 away and 9ε off the plate's plane. Both orders build. With the clause in its "undecided refuses" form, plate first refuses and block first builds, which DESIGN calls a kernel defect. In its "undecided rules the candidate out" form it builds, but with a longer plate it refuses a body the rule alone builds (by hand).
- *It restores a reach you approved removing on PR 6511:* a glue whose outcome turns on faces far from it. It reads them where the reverted code moved them unread; some of the refusals come back.
- If you want it in, the form is: undecided rules the candidate out.
- *Known gap, stated:* two records of one solid within ε can be left by a glue today and under the rule.

**PR 7140; unmeasured unless marked run.**
- *Builds today, might refuse:* a set face whose discarded part stands more than the band off the kept record; a face within a hair of ε, where the door's bound is looser than the write gate's.
- *Refuses today (run), would build:* the plate with blocks at ±0.9; the three-box chain; three bricks 0.6ε apart; three walls merged at 0.7ε per unit; the slab pair at L = 15.
- *Builds today (run), changes:* the slab pair at L = 100 goes from two top faces to one; the two-footed block with the plate listed first keeps the plate's record, where today both orders keep the block's.

**Unchecked.** Curved carriers; a given tangency; the half revolve's closure; how a later-listed member's record reaches the first step that needs it; the fold step's own output merge.

**Texts.** T1, T2, T3, T4, T4b, T5 and T6 as last put, in their written-order variants, with both T3 amendments. T4 without the whole-record addition.

**Confidence.** The defect and the runs: sure. The rule, read at the door: likely. The DESIGN parenthesis must change: sure. Written order alone: likely, and close. The clause out: likely. No wrong body came out of any run; on planes that rests on two checks not designed for it.

## For the orchestrator

**Run this round** (my probe, same place): `feet <slope> <far>`, a brick with a slot cut up from below (both feet on one record: `SurfaceKey(2v1)` printed for each), turned about y, united with a plate on x ∈ [-2, 1.5], both orders. `feet 0 7`, `0.1 7`, `0.3 7`, `0.3 30`: built in both orders, every horizontal face near z = 0 on the block's record. `feet 0.5 7`: both orders refuse, `Escalated`, `Coincidence(VertexOnFace, Moot)`, 1.0ε. The clause's outcomes on these are by hand.

**Rows I would file.**
1. The at-rest sweep and two records of one solid within ε (`census::sweep_same_solid_tangent_lines`), with the whole-record clause as one candidate remedy and the `split` probe as the starting body.
2. The union's carrier-level reads where the face is not: planes (`bool_vertex_face_side`, the far corner) and cylinders (`VertexOnCurvedFace`, `CurvedPierceUnsupported`, `Coincidence(Rim)`).
3. The debug panic in the holdings read (`overlap::place`, `Held::in_band`), order A, C, B of the three slabs at L = 100.
4. `OneRecordUncertified` reachable on a values case, from the fold and from the merge's run.
5. The half revolve's closure moved past what its edge reading read (reported by the other two; I did not check it).
6. The fold step's own output merge reading distinct records at the step's extent.

**Closes with this question.** `work/borders/union-pairwise-verdicts-that-disagree-through-lineage-refuse-as-a-kernel-defect.md`; and `work/hone/lever-a-declared-pair-by-its-contact-patch-not-both-whole-faces.md`, once a union of two reads the face that moves.

**Corrections to carry.** PR 6511's comment cites PR 5838 for words that are on PR 5780. `nary::MemberLineage`'s doc ("a superset is harmless") is false once a face has been re-recorded.
