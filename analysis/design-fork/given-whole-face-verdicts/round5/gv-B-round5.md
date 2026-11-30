## For Ev

**Decision (likely).** One rule for every act that leaves several surface records on one: an n-ary operator's sets, a union of two, the merge's run, the half revolve. Each face that would move is read against a candidate record, over that face. The kept record is the first candidate, in written order, that every moved face reads Zero against. If none holds, the act refuses, the same in every order. An n-ary union decides this at its door before the fold; a fold step carries the decision and reads no carrier.

**Terms.** *Record*: a surface description faces wear. *Set*: the member faces the pairwise one-carrier verdicts chain together, each with the faces that move with it. *Kept*: the record a set ends on; a face that takes it *moves*. *Band*: at ε = 1e-9, up to ε is Zero, ε to 10ε is undecided.

**Worked body (run on today's code).** A short slab tilted 0.5ε per unit beside a level one L long: one top face at L = 1, a refusal at L = 15, two top faces at L = 100. Under the rule the level record holds the short top over itself, so it is one top face at every L, in both orders.

**Run and not run.** Run on today's code: three slabs, a plate with blocks at ±0.4 and ±0.9 of the band, a three-box chain, three walls through the merge, the slab pair above. The rule is not built. Not run: curved carriers, a given tangency, the half revolve, a subtract, an intersect, a release build.

**Q1. The order of candidates: written order alone (likely). This is the one point still split; the other two keep today's preference first.**
- *The preference:* try first the one record that is also worn by a face the act does not touch.
- *(a) Peg glued into one segment of a two-segment bore.* Bore first: the bore's record holds the peg's face under either rule. Peg first, written order alone: the peg's record must hold both segments; if it does not, the bore's is next and holds. Peg first, with the preference: the bore's record is tried first and holds. Both rules build in both orders.
- *(b) No body builds under one rule and refuses under the other* (sure): both try the same records with the same test, and only the order differs. They can keep different records. Peg first, where the peg's record holds both segments: written order keeps the peg's, the preference keeps the bore's. A plate listed before a block with two feet on one record, one foot on the plate: written order keeps the plate's and moves the foot; the preference keeps the block's and moves the plate's top.
- *(c) Which rule DESIGN describes.* "The written order decides only which description a glued face keeps" describes written order alone, and so does DM4's "a glue keeps the earlier listed member's description". With the preference a census of keys decides first, which the author cannot see. On PR 4323 you turned down a hidden ordering for the written one ("it just hides the arbitrariness").
- *(d) At the n-ary door* the preference is defined, on the members' keys, but it is a guess: the face that makes a record "worn outside" may not survive the fold.
- *What the preference does buy:* when exactly one record is worn elsewhere, retiring the other splits no record, so faces that were one by construction stay on one. That is real and small, and it is not the reason you were given for it.
- If you want it kept, nothing else here changes: T2 and T3 have a second variant for it.

**Q2. DESIGN `[coincidence.booleans]`: the parenthesis changes (sure).**
- *What you approved:* "keeping one fixed operand's description for a merged face (chosen by a fixed rule that reads keys, never values)". You answered "this looks good!" on PR 6511, 2026-11-12.
- *The reason you were given* (the comment of 2026-11-10): keeping the first-written operand's made one body build in one operand order and refuse in the other, the peg in the bore; so a key rule should choose.
- *Why it no longer needs that rule:* a record that does not hold is now passed over, so the peg builds in both orders, (a) above. What "never values" protected is kept: values never choose between two descriptions that both hold.
- *Wording, signed:* "(the first written that holds every face it takes: values rule a description out, and between two that hold the written order chooses)".

**The texts.**
- **T1, T4, T5, T6:** signed as put.
- **T2:** signed, first variant: "a glue keeps the first listed member's description that holds every face of its set (a subtract's `from` is listed first)".
- **T3:** signed, first variant, the one beginning "The order is the order written".
- **T4b:** amended. The bullet's first sentence still describes a census of keys and a first reading over both faces, and its loop sentence has nothing left to repeat. Its first three sentences become:
  > Its glue door picks each pair's kept record by `[topo.one-record.kept]`: each face that would move, with the faces that move with it, is read against the candidate record, over that face. Where no record holds, the pair is not glued, and the stage that meets it refuses it with the coincidence decision's own lever.

  The bullet's last sentence ends at "…keeps the record it was left on."

**PR 7140, unmeasured unless marked run.**
- *Builds today, might refuse:* a set face whose discarded part stands more than the band off the kept record; a face within a hair of ε, where the door's bound is looser than the write gate.
- *Builds today (run), changes shape:* the slab pair at L = 100, from two top faces to one.
- *Refuses today (run), would build:* the plate with blocks at ±0.9, the three-box chain, three bricks 0.6ε apart, three walls merged at 0.7ε per unit, the slab pair at L = 15.
- *Keeps a different description:* any glue where today's census picks the second-listed record and the first-listed also holds.

**Confidence.** The rule, read at the door: likely. Written order alone: likely, and close. The DESIGN parenthesis must change: sure. T4b's amendment: likely.

## For the orchestrator

**Q1.** Split two to one, and it is a preference among sound answers, so it can go to Ev as one line. (b) is sure by construction: the candidate set and the admissibility test are the same under both rules. The third body where the kept record differs is a merge: F1 and F2 adjacent, F3 elsewhere sharing F2's record. The preference keeps F2's record, so the merged face and F3 stay one record; face order keeps F1's and F3 is left alone on F2's.

**Q2.** From the thread as I read it last round (read-only). Ev's own comments on PR 6511 are two on the thread, besides three inline on the diff of 2026-11-04 asking for less detail: 2026-11-04, "i think the contents here match what has previously been agreed upon--lmk if you disagree--but much of this is too detailed for something that explains the high level design", and 2026-11-12, "this looks good! sorry for the delay". The 2026-11-10 comment that states the two points and the peg is an orchestrator's. Ev's 2026-11-04 comment argues for keeping T6 short; the signed wording is one parenthesis.

**T4b, why amended.** `[topo.one-record.boolean]` opens "Its glue door reads each pair over its two faces first; those it decides one carrier are the decided faces its census starts from (`boolean::glue::GlueCensus`): the kept side and the moved side's faces…" and its third sentence ends "…the census and the reading are taken again over the pairs that remain until none drops." Changing only the second sentence leaves the first describing the reading and the census the rule replaces. Under written order alone no census remains. With the preference kept, the census is taken once over the faces that end on one record, which no longer depends on the order tried, so the loop sentence goes in that variant too.

**One sentence a reader may cite against the rule.** `[tolerance.epsilon]`'s gloss, "the distance of each face's own points from the other's carrier for parallelism", is agent text from commit `3e1da7e374` and reads both ways. For a glue the geometry governed is the face that moves. I would not reword it here; say so to Ev if asked.

**Run this round.** Nothing run and nothing fetched; the bullet and the DESIGN clause were read on this branch.

**Still unchecked.** The half revolve's closure. The step's own output merge reading distinct records inside a fold. How the set's record reaches the first step that needs it.
