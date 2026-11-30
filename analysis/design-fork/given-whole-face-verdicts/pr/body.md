**One decision, and it changes a sentence you approved.** The unit building the whole-face verdict types (the code under PR 7634) found that an n-ary union's fold acts on pairs of surface records that no verdict ever read. Three designers weighed it over nine rounds and agree on everything below; one of them ran today's code. This PR is stacked on PR 7634's branch because one of its edits is to that PR's second sentence.

**The rule, for every act that leaves several surface records on one** (an n-ary operator's sets of faces, a union of two, the merge's run of faces, the half revolve):

> Each face that would move, with the faces joined to it by an edge on the same record, is read against a candidate record, over that face. The kept record is the first candidate, in written order, that every such face reads Zero against. An undecided reading only rules a candidate out. Where no candidate holds, the act refuses, the same in every member order.

An n-ary operator decides this at its door, before the fold, once per set of faces its pairwise verdicts chain together; a fold step carries the decision, checks each act against it by keys, and reads no carrier.

**What you are asked to change, most yours first** (the diff; six passages in four files):

1. **`docs/DESIGN.md` `[coincidence.booleans]`, which you approved.** "(chosen by a fixed rule that reads keys, never values)" becomes "(the first written that holds every face moved onto it: values rule a description out, and between two that hold the written order chooses)". You answered "this looks good!" to the first on PR 6511 (2026-11-12). The reason you were given then: keeping the first-written operand's description made a peg glued into one segment of a two-segment bore build in one operand order and refuse in the other, so a rule on keys should choose. Under the rule above a description that does not hold is passed over, so the peg builds in both orders (worked by hand; the rule is not built). What "never values" protected stays: values never choose between two descriptions that both hold. Your own words on which description is kept are on PR 5780: "the principle here is basically 'well it's arbitrary and here are a bunch of bad ways to choose' and not 'yeah we definitely need to keep the first one' … i do think taking one carrier is simpler and fine". (The comment on PR 6511 that put this to you cites PR 5838 for a ruling; two designers searched that PR and found no such words, so I do not repeat it.)
2. **PR 7634's second sentence, its middle clause** (the one clause the designers split on there, kept in that diff). "A verdict used over more or less reads the extent it is used over" is struck, and before the corner sentence goes: "A Zero stands over any part of the extent it was read over, and a definite sign over any extent that holds the one it was read over; a verdict used otherwise reads the extent it is used over." *Why:* read literally the old clause forbids the fold's own sound case, a Zero read over a whole face and used over a piece of it. The new sentence is right in all four cases (a Zero over less and a sign over more stand; a Zero over more and a sign over less do not). This also settles the keep-or-strike split of PR 7634.
3. **`crates/editor-core/REFERENCES.md`, DM4** (agent text; your "sounds good!" on PR 4323, where your own words asked for order independence). "One verdict per carrier pair" becomes "One record per set of faces": its two sentences saying the fold reads the pass's verdict through each face's member parents and that every contact the fold meets was judged are false of surface records (after a glue, a face of one member wears another member's record), and are replaced by the rule; "a glue keeps the earlier listed member's description" becomes "the first listed member's description that holds every face of its set".
4. **`crates/topo/README.md` `[topo.one-record]`**, three clauses (agent text that landed with PR 6505's code and was not put to you): the kept record is chosen by the rule, where it was a census of keys; a token is minted only from readings of the kept record against each record it retires, over each face that moves, where it read "once, over the decided faces and every moved face"; and the Boolean's glue door reads each face that moves against the candidate record, where it read a ball round both faces. **This binds a union of two as well.** It is the tilt you asked about on PR 5737 ("wait, is the 0.4eps tilt refusing even wrong"; your ruling there: "tolerance.epsilon should meter an angle in whatever way is required to make all geometry correct to within epsilon").

**Rejected, each by a body.**
- *Reading the missing pairs in the fold step:* three slabs with flush tops build in one member order and refuse in another, which DESIGN `[operations.operators]` calls a kernel defect. The designer who proposed it withdrew it on its own body.
- *Reading every pair of a set:* a plate with blocks at +0.9 and −0.9 of the band refuses, though on the plate's description every face lies within 0.9ε.
- *Keeping today's preference* (try first the one record also worn by a face the act does not touch, then written order): it keeps a member's surface on one record where another member is listed first (a peg before a bore whose two segments share no edge). Each designer held both sides of this at some round; all three end on written order alone: it only reorders candidates, so it can be added later without making any body refuse. Say "keep the preference" and three of the texts take the variant all three have signed for that case.
- *Also reading the far faces of a retired record* (so that one solid's surface never ends on two descriptions within ε): two designers proposed it in round 8 and all three leave it out as a row of its own. No need is shown (the at-rest check does read such a pair of cylinders, but no body reaching it could be built: the union refused first in ten poses), and it newly refuses a body that builds today. **The gap is real and stated: a glue can leave one solid's surface on two descriptions within ε, today and under the rule.**

**What was run, and what was not.** Run, on today's code only: three slabs with flush tops, one tilted 0.5ε per unit (of four member orders two build, one ends in the refusal the topo README names a kernel defect, one hits a debug assertion); a short tilted slab beside a level one L long (one top face at L = 1, a refusal at L = 15, two top faces at L = 100); a plate with blocks at ±0.4 and ±0.9 of the band; a three-box chain; three walls through the merge (merged with a corner 0.90ε off a description never read against it); a two-footed block; a solid with one cylinder surface on two descriptions. **No wrong body came out of any run; on planes that rests on two checks nobody designed as guards.** Not built: the rule. Every "under the rule" is worked by hand. Not run: curved carriers, a given tangency (which moves no face, so no write gate stands behind it), the half revolve, a subtract, an intersect.

**Bodies whose outcome would change** (your condition on PR 7140; unmeasured unless marked run, and the unit that builds the rule counts them and brings back any class of valid bodies that newly refuses before it lands):
- *Refuse today (run), would build:* the plate with blocks at ±0.9; the three-box chain; three bricks 0.6ε apart; three walls merged at 0.7ε per unit; the slab pair at L = 15.
- *Build today, might refuse:* a member face whose discarded part stands more than the band off the kept description (the door reads whole member faces); a face within a hair of ε.
- *Build today (run), change:* the slab pair at L = 100 goes from two top faces to one; some glues keep the other operand's description.

**Sequencing, which is mine.** Like PR 7634 this stays open until the code that makes it true joins it. The unit in flight builds now what every answer needs (a one-carrier verdict that holds its two records and what it was read over; actors taking a use checked by keys). The rule is its own unit after your answer. The rounds, the probe and the rows filed are in `work/oneround/log.md`, the entries of 2026-11-30 from 17:20Z.

The three designers' final texts follow verbatim. T1 to T6 and T4b in them are the passages of this diff.

---

## Designer A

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


---

## Designer B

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


---

## Designer C

**Decision (likely).** Every act that leaves several surface records on one follows one rule: a union of any number of members (two included), the merge's run, and the half revolve.
- Each face that would move, together with the faces joined to it by an edge across which both wear one record, is read against a candidate record, over that face.
- The kept record is the first candidate, in written order, that every such face reads Zero against.
- An undecided reading passes a candidate over. If none holds, the act refuses, the same in every order.
- An n-ary union decides this at its door, before the fold. A fold step carries the decision and reads no carrier.

The defect this fixes: a fold step moves a face onto a record that no verdict ever compared it with. Step k leaves member G on F's record; step k+1 moves H onto F's record on the G–H verdict alone. Two in-band verdicts compose into one nobody read.

**Worked bodies (run on this branch, today's code).**
- **Three slabs with flush tops:** C short and tilted 0.5ε per unit, A level, B level and 100 long. Of four member orders, two build, one ends in a refusal the README calls a kernel defect, and one panics (debug build). Under the rule, A's record holds C and B, so every order builds the same body.
- **A short tilted slab beside a level one L long:** one top face at L = 1, a refusal at L = 15, two top faces at L = 100. Under the rule: one top face at every L.

**Run and not run.** Run on today's code: the slabs, a plate with blocks at ±0.4 and ±0.9 of the band, a three-box chain, three walls through the merge, the slab pair, and one solid with its cylinder on two records. The rule itself is not built: every "builds under the rule" above is worked by hand.

**What you approved that changes.**
- **DESIGN `[coincidence.booleans]`:** "(chosen by a fixed rule that reads keys, never values)", approved on PR 6511 ("this looks good!"). The reason you were given: keeping the first-written operand's record built a peg in a two-segment bore in one operand order and refused it in the other. Under the rule, a record that does not hold is passed over, so the peg builds in both orders. T6 replaces the parenthesis.
- **Your words on PR 5780:** "well it's arbitrary and here are a bunch of bad ways to choose … taking one carrier is simpler and fine". The new rule keeps the choice simple, and values only rule a record out.
- **Ratified text that also changes (all agent-written):**
  - DM4's fold paragraph: approved in passing on PR 4323; your own words there asked for order independence.
  - The pair door's "ball of both faces" extent.
  - `[topo.one-record]`'s census of keys.

**Q1, the candidate order: written order alone.**
- A census preferring a record that is also worn outside the act would keep a member's surface on one record when another member is listed first. No reader is shown to need that.
- It only reorders candidates, so it can be added later without making any body refuse.

**The whole-record clause** (a retired record's other faces read against the kept record, moving if Zero): **a row of its own, not this question.**
- **No need is shown.** The at-rest check that reads two faces of one solid on two records exists in the code. A run could not reach it: every pose with axes in the band was refused earlier by the union itself.
- **It would newly refuse a class that builds today:** a far face of a retired record standing in band of the kept one.
- **It reopens the moved set you ruled on in PR 6511.**
- **Stated as a known gap:** a glue can leave one solid's surface on two records within ε, today as under either rule.

**PR 7140** (unmeasured unless marked run).
- *Refuses today (run), would build:* the plate with blocks at ±0.9, the three-box chain, three bricks 0.6ε apart, three walls merged at 0.7ε per unit, the slab pair at L = 15.
- *Changes shape:*
  - the slab pair at L = 100 (run), from two top faces to one;
  - glues where today's census keeps the second-listed record and the first-listed also holds.
- *Builds today, might refuse:*
  - a set face whose discarded part stands more than the band off the kept record (the door reads whole member faces);
  - a face within a hair of ε, where the door's bound is looser than the write gate.

**Unchecked:**
- curved carriers;
- a given tangency, which moves no face and so meets no write gate;
- the half revolve's closure;
- how a later-listed member's record reaches the first step that needs it;
- whether the step's own output merge reads records the door did not decide.

**Texts.** I sign T1 (with the edge-closure clause and no apart clause), T2 and T3 (written-order variants, both T3 amendments), T4 (replacing the token clause's last sentence), T4b (the compact candidate, bullet's last sentence deleted), T5 (before the turn sentence), and T6.

**Confidence.**
- The defect is the record, not the extent: sure.
- The rule, decided at the door: likely.
- The pair door is bound by it: likely.
- Written order alone: likely, and close.
- The whole-record clause as its own row: likely.
- The texts: likely.


---

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01EdpJs4dRmhgaKbdqQzfNmw
