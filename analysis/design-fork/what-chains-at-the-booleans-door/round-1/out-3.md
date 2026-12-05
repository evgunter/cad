## For Ev

**Recommendation (likely).** Keep the door as built. A set is every face the held pairs chain together, whether the pairs meet over an area, along an edge or at a point. A set that no record holds refuses, in every operation and every member order. So the walled body refuses in all six operations, and that should go to you as the class you asked to hear about (PR 7140). It is the cost PR 8220 predicted for acting on whole faces at the door. **Change the output-merge sentence**: the Boolean's own output merge should be the ordinary merge, not a merge that only joins faces already on one record.

**Premise check.** The brief asks "which faces must end on one record". On the current design that question has no free answer. Three approved rules together force the refusal, so building this body means changing one of them:
1. A margin decided Zero glues (D10 ladder).
2. A glued one-carrier pair is on one record before the operation reads past its door (PR 8220; C4 "every later stage reads them by key").
3. A face is read against a candidate record over that face only (PR 7926).

Rule 3 makes B2 (the tool's bottom) a true member of two surfaces. B2 lies within ε of the leaning top's plane over B2 (3e-10 to 6e-10 off), and exactly on the level top's plane. Both readings are genuine Zeros. Rule 2 then asks for one record for B2, A1 (the leaning top) and A11 (the level top), and none exists. Tolerance closeness is not transitive. B2 is a short face that sits near two long surfaces at the place where they nearly meet, so it links them. Nothing is wrong in the build. The question is which rule gives way.

I checked whether the link could be limited to pairs that share area. It cannot, for two reasons:
- **Edge-only pairs are needed.** PR 8220's own motivating body (three slabs with flush tops) consists of edge-only pairs. The uncommitted experiment turned 74 tests red with `OutputRunOnRecords` and 34 with flush-corner escalations.
- **The overlap door can't answer the question.** It returns `CarrierTilt` for (A1, B2), not "touching boundary", and gives no positive answer for spheres, cones or tori (44 red).

Also, the "flush or wider" part of the 33 crossing results includes tools that share area with both tops. There B2's coincident regions need one record with A1 and with A11 for any door that acts on whole faces, so those refuse under every option below except Defer (sure).

**Option 1 — Keep (recommended).**
- *What it makes true:* inside a Boolean, no two faces the door decided are one surface wear two records. The rule has one state everywhere. Refusals do not depend on member order.
- *Walled body:* A∪B, A∩B, B∪A, B∩A, A∖B and B∖A all refuse `NoRecordHolds { [[A1, A11], [B2]], undecided: true }`. The worked example below shows why.
- *Two slabs and a block:* refuses the same way (the base also refused, by another route).
- *Newly refuses compared with the base:* the walled family at a length where the far end of the leaning top leaves the Zero; the smallest is the walled body itself. Also the wider-tool variants.
- *Newly builds compared with the base:* the walled family at length 1 with the lean, A∖B (the base gave `OneRecordUncertified`).
- *Cons:* a union in which B lies wholly inside A refuses, although B2 is interior to A and never appears in that result. That is the honest price of deciding at the door before the operation knows what survives.
- *Reversible:* yes.

**Option 2 — Defer (the alternative).** Where no record holds a set, the door does not refuse. It glues the set's pairs under their class (corners read the class, per C4) and moves no face of that set. The faces reach the result on their own records, and the output merge, as the ordinary merge, joins what its own reading decides.
- *Walled body:* all six build as on the base. A∖B joins the pit's floor with A11 on A11's record; A1 stays a separate face. This is because the merge reads a pair over both faces (`planes_continue` over `pair_extent`, the same reading as at-rest check 12). Over x in [-50, 2] that reading does not hold A1 and the floor as one plane, but it does hold the floor and A11.
- *Two slabs and a block:* probably still refuses at a later stage (unverified).
- *Pros:* every body that builds under Option 1 builds identically. Only sets Option 1 refuses change.
- *Cons:*
  - It brings back, for those sets, the two-record glued pair that PR 8220 removed. Every reader inside the operation that meets such a pair reads values against two records. PR 8220 rejected exactly that ("each conversion is kept in step by hand and is a place the defect can return").
  - Member-order dependence (the three-slab defect) can return for those sets.
  - It makes permanent the interim `Seed::Deferred` state, which today exists only for curved sets.

I lean to Keep. PR 8220 is the later redesign and you approved it as "simpler". Defer is the coherent way back if you would rather build these bodies than keep one state.

**Rejected:**
- *Read each moving face over both faces of the pair* (the base's symmetric reading). It builds the walled body but refuses a small block resting on a long leaning top, which the head builds. It is the "ball round both faces" reading that PR 7926 replaced.
- *Let written order pick which record the bridging face joins, and leave the other pair unglued.* This drops a Zero verdict, against D10. With the walled body's face order it would also unglue the exactly coplanar pair (A11, B2) while keeping the tilted one.

**The merge sentence (sure on substance, likely on wording).** `[topo.one-record.merge]` now says the output merge "joins only runs on one record, which its glue door left them on, and refuses a run on more than one (`MergeCoplanarError::OutputRunOnRecords`): it decides no carrier pair from values on the pieces of faces the door declined whole."
- *Provenance:* agent text. It was listed in PR 8220 under "settled without a ruling, for your information", and only as "joins only runs already on one record". The refusal was never put to you.
- *The code reads values anyway:* it forms the run by reading values (`faces_continue`) and only then refuses.
- *The reason given is unsound.* Your approved extent sentence (PR 7926) says a Zero over a piece does not contradict a not-Zero over whole faces, because a definite sign stands only over extents larger than the one it was read over.
- *Refusing gains nothing:* faces left on two records that the merge's reading calls one fail the finished-body gate at rest (`MergeableFacesAtRest`) anyway.
- *Effect of using the ordinary merge:* it acts on such a run (`one_record_of_run`, kept by the same rule) and builds a valid result with maximal faces. Its only refusal, `RunUnheld`, applies to runs that the current code already refuses. So it makes no body newly refuse and can only turn `OutputRunOnRecords` into a build (sure). I could not name a body that reaches it under Option 1. Under Option 2 it is needed.

**Text changes.**
- `[topo.one-record.boolean]`. Current: "The pairs a record holds chain into sets of faces, and the door picks each set's kept record by the same rule; a set no record holds refuses the operation."
  - Option 1: "The pairs a record holds chain into sets of faces: two pairs that share a face are in one set however their faces meet (over an area, along an edge, at a point), since a face wears one record. The door picks each set's kept record by the same rule. A set no record holds refuses the operation (`BooleanError::NoRecordHolds`), in every member order, though every pair of it is held: its pairs' Zeros cannot all stand on one record, and no reading decides which to drop."
  - Option 2 replaces the last two sentences with: "A set no record holds is not acted on: its pairs glue under their class, its faces keep their records, and the output merge decides what joins."
- `[topo.one-record.merge]`, both options: "The Boolean's own output merge is this merge: a run on one record joins by key, and a run its margins decide one carrier across records is the act followed by the surgery, kept by `[topo.one-record.kept]`. Its Zero over pieces of faces stands beside the door's ruling over whole faces, which it does not contradict."
- C4's "a one-carrier pair's moved faces are left on one surface record before the operation reads past its door": unchanged under Option 1; Option 2 adds "where a record holds its set".

**Worked example (why the walled set refuses).** The candidates are 7v1 (A1's record), 14v1 (A11's) and B2's record. For each, every face that would move is read over itself:
- 7v1: A11 moves. At x = 53, 7v1 sits about 1.6e-8 above A11. That is in band, so 7v1 is passed over.
- 14v1: A1 moves. At x = -50, A1 is 1.5e-8 off. In band, passed over.
- B2's record: both tops move, with the same misfits.

No candidate holds, and the rulings are undecided. Each pair alone held: B2 over itself reads Zero against both 7v1 and 14v1.

**Confidence:**
- Recommendation: likely.
- "Three rules force the refusal": sure.
- "Area-only links are unbuildable today": sure (from the brief's measurements).
- "Defer builds all six as on the base": likely (inferred from the base's check-12 reading, not run).

## For the orchestrator

- **Inputs read:** the designer prompt, the problem statement, `[topo.one-record]`, C4, the glue-door doors, geom-core "Float rounding", `glue.rs` (`decided_glue`, `Set::chained`, `Set::kept`, `Seed`), `merge_faces.rs` (`merge_coplanar_faces_staged`, `planes_continue`, `faces_continue`), the unit row, and the bodies of PRs 7926 and 8220 with Ev's comments. Nothing was built or run.
- **Assumed, not checked:**
  - That the base's A∖B result validated with A1 and the floor on distinct records. This implies `planes_continue` over `pair_extent` reads them as not one plane, definitely and not in band. Option 2's "builds as base" rests on this.
  - That the wider-tool members of the 33 share area with both tops. The brief's "flush with the wall or wider" suggests so; the reviewer's breakdown by pose would confirm it.
- **Doc vs code mismatch:** `merge_coplanar_faces_one_key`'s doc says it decides "no carrier pair from values", but the grouping it refuses on is formed by `faces_continue`, which is a value reading. The README sentence repeats the claim. Whichever option Ev picks, this text has to change.
- **Not answered elsewhere:** the PR 8220 body promised the "member face certified whole" class would be counted and brought to Ev. The walled family is a member of that class or its close neighbour; framing it that way to Ev ties the report to what Ev already approved.
- **The refusal's recourse is unstated.** `NoRecordHolds` with `undecided: true` carries no lever. By D10 an in-band refusal should name the coincidence decision's lever. Tightening ε below B2's misfit to 7v1 (about 3e-10) would plausibly unlink (A1, B2) and build the body; this is unverified. Worth an issue against `BooleanError::NoRecordHolds` whichever option is chosen.
- **Stage-2 interaction:** Option 2 would make `Seed::Deferred` permanent for planar sets. It is documented as an interim for curved sets (`work/oneround/a-moved-curved-face-on-a-clone-record-brings-a-pair-into-the-section-stage.md`), so the n-ary stage would inherit the two-state glue.
- **Probes owed if Ev picks Defer:** the three-box chain and three flush slabs in all six orders, with one top leaning so that no record holds the set. That would check for return of member-order dependence.
