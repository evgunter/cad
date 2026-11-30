## For Ev

**Recommendation (likely).** The n-ary union's fold has no extent problem; it has a record problem. The fold moves a face onto a surface record that the verdict it was given never read. The fix belongs at the n-ary door, before the fold. Group the member faces the pairwise verdicts will leave on one record. Read every pair of records in each group against each other, over the faces that wear them. Hand the steps that group verdict, minted from the faces. The steps still decide nothing. PR 7634's three sentences need no change for this and can merge as they are. Two ratified texts change: DM4's fold sentence and one clause of `[topo.one-record]`.

**Terms.**
- **Record:** a surface record. A face wears one.
- **Act:** `Body::one_record`, which moves faces onto a kept record.
- **Band:** the tolerance band. "Within band" is a Zero.
- **Group:** the member faces that the one-carrier verdicts chain together, so that the fold ends them on one record.

**Premise check.**
1. *The flow is as described (sure).*
   - `given_verdicts` puts a given Rest/Continuation pair into the step's one-carrier set without reading it.
   - `OneRecordTokens::of_result` then mints the step's token from that pair, like a decided pair.
   - The lump, the merge and the act consume it.
2. *But "used over more than it was read over" is not the defect (likely).*
   - The joining member's face is always an unchanged member face, and the overlap the step acts on lies inside it. The verdict's own ball (enclosing both judged faces) usually covers the region.
   - Where an accumulation face overlaps the joining face beyond that ball, some other member face in its lineage overlaps it too, so that pair was judged as well.
   - What changes is the **record**. The act in step k leaves member face G on member F's record. The given G–H verdict compared G's record with H's. Step k+1 moves H onto F's record, and nobody ever read the pair (F's record, H's record).
   - That is two verdicts composing into one neither decided. `[topo.one-record.boolean]` says this never happens ("so two verdicts never compose into one neither decided"), and the binary glue door prevents it by reading again over every moved face. The fold does not read again.
   - No face growth is needed for this: G only has to be re-recorded.
3. *A Distinct judgement is lost (sure).* `GlueVerdict::of_rows` keeps only the glued rows. `given_pairs` refuses only when two glued classes disagree. So a pairwise judgement that F and H are apart never reaches the step that glues them through G.
4. *The lever sentences are not the tool for this.* No lever length makes F-vs-H true. It was never read at any lever.

**Worked case (body: sure on the code path; outcome: unsure, not run).** Take three boxes and a band b.
- m0's top face F lies on z=0 over [0,1]×[0,1].
- m1's top face G lies on z=0.9b over [1,2]×[0,1], against m0's side.
- m2's bottom face H lies on z=1.8b over [1.2,2]×[0,1], resting on m1.

The pairwise verdicts:
- F–G: Continuation (0.9b apart).
- G–H: Rest (0.9b apart).
- F–H: Distinct (1.8b apart) if their boxes meet; either way, not handed on.

`Union([m0,m1,m2])`:
- Step 1 keeps F's record and moves G onto it (0.9b). The merge then makes face FG.
- Step 2 is given G–H as Rest, through FG's lineage. It keeps the accumulation's record, z=0, and moves H's material 1.8b onto it, on no reading.

`Union([m1,m2,m0])` keeps G's record. Each move is then 0.9b, and it builds.

So list order decides whether it builds, which DESIGN `[operations.operators]` calls a kernel defect. In the failing order there are two possible outcomes, and I have not established which happens:
- the act's write-gate certification refuses as `OneRecordUncertified`, a refusal labelled a kernel defect; or
- where the union's Rest pair discards everything that moves, the result rests on a record that is 1.8b off its geometry.

**The options, as final states.**

*A. Group census at the n-ary door (recommended).*
- **What it makes true:**
  - Every record the fold puts on one record has been read against every other record in its group. Each pair is read over a ball enclosing the faces wearing either record. The verdict is a whole-face verdict over a set of faces, minted by the n-ary door from member faces it holds.
  - Fold steps take that type in their signature, and the lineage routes it. `MemberLineage`'s "a superset is harmless" then becomes true: every accumulation face wearing the group's record is made of group faces.
  - The steps still decide nothing (DM4's purpose, that a piece is never judged at its own extent, kept).
  - Refusals do not depend on the order: the group comes from the order-free pairwise verdicts, and its reading reads every pair. The kept record stays the first-listed member's, as REFERENCES says. Since every record is within band of every other, which one is kept cannot change whether the union builds.
- **Consequences:**
  - The case above refuses in every order. That is the fail-loud answer to non-transitive tolerance.
  - A plate with two patterned blocks at +0.9b and −0.9b also refuses, where checking each block against the kept record alone (B) would build in some orders.
  - The tool-parts path (`nary::tool_parts`, contact records folded as Rest) groups its records the same way.
  - A given tangency's margin is read against the record its face will wear, which the door knows before the fold.
- **Reversible:** yes. It is one pass at one door.

*B. Read each record against the kept record only (a star, not every pair).*
- **Pros:** fewer reads, and it builds the ± blocks when the plate comes first in the list.
- **Cons:** whether a union builds depends on the list order, because the kept record follows the list, and DESIGN forbids that. I reject it unless DESIGN's order rule is meant to give way.

*C. Steps re-decide given pairs over their own faces (the binary door's re-read).*
- **Pros:** local, and it uses an existing door.
- **Cons:**
  - It overturns DM4's reason: a piece judged at its own extent decides by order.
  - The case above still builds in one order and refuses in another.
- Rejected.

*D. Hand Distinct judgements on and refuse on a conflict.*
- **Cons:** it catches only overlapping chains. With F=[0,1] and H=[1.2,2] there is no F–H judgement to conflict with.
- It is a patch. Rejected.

**Ratified text I would change.**
1. **`crates/editor-core/REFERENCES.md` DM4** currently reads: "every coincidence between two members is judged once, pairwise, before the fold …; the fold reads those verdicts through each face's member parents and decides no carrier pair again".
   - **Becomes:** each set of member faces the verdicts leave on one record is also read once as a set, every record against every other over the faces wearing them, and the fold reads those verdicts and decides none again.
   - **Provenance:** commit `613d0b56dc`, PR 4323, FORK-S4U round 3. The text was written by an agent designer. Ev approved it with "sounds good!", and Ev's own words on it asked for order-independence tests and debug asserts. So its weight is low, and the change serves what Ev did ask for.
2. **`crates/topo/README.md` `[topo.one-record]`.** Lift "two verdicts never compose into one neither decided" from the Boolean bullet into `[topo.one-record.token]`, so that it binds every act (the fold, the merge's run, the half revolve): a token moves a record onto the kept one only on a reading of those two records over the faces it moves.
   - **Provenance:** commits `215165e60d` and `f8fbcfe3f9` (2026-11-10/11). I did not check whether Ev approved it in his own words.
3. **PR 7634's three sentences:** no change. The middle sentence ("used over more or less reads the extent it is used over") holds under A. The census reads what the act uses, and a group verdict holds its region, not a lever, as sentence 3 says.

**The same shape elsewhere.**
- **The merge's run (likely):** `merge_coplanar_faces` builds runs from pairwise adjacent continuations (`faces_continue`), then moves the whole run onto one record (`one_record_of_run`). Three adjacent faces F1~F2~F3, each pair within band but F1 to F3 beyond it, compose the same way. Item 2 covers it.
- **The tool-parts contact records:** sure, the same path as the fold.
- **The binary glue door:** sound. It reads again over the moved faces and forbids composition.
- **Not checked:** the census, the editor's replay, the split's rule read again at each vertex, and `one_record`'s seam verdict.

**Confidence.**
- The flow: sure.
- The defect being the record and not the extent: likely.
- The order-dependent outcome being reachable: likely.
- What the failing order produces: unsure.
- Recommendation A: likely.

## For the orchestrator

- **An error in the brief:** `merge_faces.rs` is `crates/topo/src/merge_faces.rs`, not under `boolean/`.
- **Not built or run.** The three-box body above is the test to write first. Run both list orders, and also the variant with H=[0.5,2], whose overlap reaches F's part. That shows whether the write gate refuses (`OneRecordUncertified`) or a wrong body passes. Either way it breaks DESIGN's rule on order.
- **Assumed:** that `kept_of` in step 2 keeps the accumulation's (first-written) record. I read this from `[topo.one-record.kept]`; I did not trace it for given pairs.
- **Assumed:** that a merged face wears the record the step-1 token left. This follows from "a pair the Boolean glued one carrier reaches it on one surface record".
- **Off-question defect:** `MemberLineage`'s doc says handing a verdict to a face that wears a member's carrier "decides the same pair". That is false once an act has re-recorded the face. File it with the fold issue.
- **Off-question defect:** in the binary door, a face moved by an earlier token keeps its record, so a later glued pair may be lumped while its two faces stay on two records. I did not check whether the lump then acts across two records. It is worth an issue if so.
- **The unit building the whole-face type:** under A, its "one mint that takes the face" extends to the n-ary door minting over a group of member faces. A fold step receives that verdict and never mints one. Tell the unit before it closes `GivenDecision`'s Rest and Continuation.
- **Framing rejected:** yes (record, not extent). Ratified text changed: yes (the DM4 sentence and `[topo.one-record]`); PR 7634's sentences unchanged.
