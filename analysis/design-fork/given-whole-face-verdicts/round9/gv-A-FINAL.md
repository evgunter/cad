## For Ev

**Decision (likely).** Some acts leave several surface records on one: an n-ary union's fold, a union of two, the merge's run, the half revolve. All of them follow one rule.
- **The rule.** Each face that would move, with the faces joined to it by an edge on the same record, is read against a candidate record, over that face. The kept record is the first candidate, in written order, that every such face reads Zero against. An undecided reading only rules a candidate out. Where no candidate holds, the act refuses, the same in every order.
- **In the n-ary union:**
  - The pass's one-carrier verdicts chain member faces into sets.
  - The door decides each set's record before the fold.
  - A fold step carries that decision, checks each act against it by keys, and reads no carrier.
- **The defect this answers (sure).** A fold step today glues a pair it was handed as a bare class. It then moves faces onto a record that no verdict read against them. A merged face can wear a third member's record, so two in-band verdicts compose into one that no one decided.

**Worked bodies, run on this branch on today's code. Not one was run under the rule, which is unbuilt.**
- *Three slabs with flush tops:* C short and tilted 0.5ε per unit, A level, B level and 100 long. Of four member orders, two build, one ends in `OneRecordUncertified` (a refusal the README calls a kernel defect), and one panics in a debug build. Under the rule, A's record holds C and B over their own faces, so every order builds the same body.
- *A short slab tilted 0.5ε per unit beside a level one L long:* one top face at L = 1, a refusal at L = 15, two top faces at L = 100. Under the rule: one top face at every L.
- *Also run today:*
  - a plate with blocks at ±0.9ε: refuses in all six orders;
  - a three-box chain: refuses;
  - three walls merged: build with a corner 0.90ε off a record never read against it.
- *Not run:* curved carriers, a given tangency, a subtract, an intersect, a release build.

**What you approved that changes.**
- **DESIGN `[coincidence.booleans]`:** "(chosen by a fixed rule that reads keys, never values)". You approved it on PR 6511 with "this looks good!". The reason you were given was a peg glued into one segment of a two-segment bore, which built in one operand order and refused in the other. The rule now builds the peg in both orders by ruling records out on values, while values never choose between two records that both hold. On PR 5780 you said the choice "is arbitrary" and that "taking one carrier is simpler and fine". T6 keeps that.
- **Agent text you approved in passing:**
  - DM4's fold paragraph (PR 4323): "decides no carrier pair again" stays, and the pass now decides sets.
  - `[topo.one-record]`: the kept rule, the token's extent, and the Boolean's reading.
- **PR 7634's middle clause of sentence 2:** it would forbid DM4's own sound case, a Zero read over a whole face and used over a piece of it. T5 replaces it.

**Q1, which record comes first.** Written order alone. The alternative, trying first a record that is also worn by a face the act does not touch, would only keep a member's surface on one record where another member is listed first (a bore's two segments not joined by an edge). It only reorders candidates, so adding it later makes no body refuse.

**The whole-record clause: not in this question; its own row.** The clause would read every other face of a retired record and move those that read Zero.
- *Test:* no need is shown. A same-solid check in the at-rest census does read two faces of one solid on two records (by reading). But no body that reaches it with the two in band could be built: the union refused first in ten poses.
- *Cost:* it can newly refuse a body that builds today, where a far face stands in band of the kept record. Moving every face of a record was built once (PR 6505) and reverted with your approval.
- *Stated as a known gap:* one solid's surface can end on two records within ε, under either order rule.

**PR 7140, all unmeasured unless marked.**
- *Refuses today, would build (run today):* the ±0.9ε plate; the three-box chain; three bricks 0.6ε apart; three walls merged at 0.7ε per unit; the slab pair at L = 15.
- *Changes shape:*
  - the slab pair at L = 100 (run), from two top faces to one;
  - glues where today's key census keeps the second-listed record and the first-listed also holds.
- *Builds today, might refuse:*
  - a member face whose discarded part stands past ε off the kept record (the door reads whole member faces);
  - a face within a hair of ε.

**Unchecked:** curved carriers; a given tangency (no write gate behind it); the half revolve's edge closure; how a later-listed member's record reaches the first step that needs it; the step's own output merge on distinct records.

**Texts:** T1, T2, T3 (with both amendments), T4, T4b, T5 (placed before the turn sentence) and T6, as last put.

**Confidence.**
- The defect and the flow: sure.
- The rule, and that it is read at the door: likely.
- That the rule ends the order dependence: likely.
- Written order alone: likely, and close.
- Leaving the whole-record clause out: likely.
- That no body is wrong today on planes: likely.

## For the orchestrator

- **Rows to file:**
  1. Two records of one solid within ε, and the census sweep (`census::sweep_same_solid_tangent_lines`); the whole-record clause is a candidate fix.
  2. Carrier reads past the face in the union: `bool_vertex_face_side` far past the joining face, and on cylinders `VertexOnCurvedFace` / `CurvedPierceUnsupported`.
  3. The `overlap::place` debug panic.
  4. `one_record_across`'s closure reads only the two faces.
  5. The merge's run composes verdicts. This one is fixed by T3/T4, so file it only if those wait.
- **I withdraw my round-8 T4 addition** (the clause), on the need test above.
