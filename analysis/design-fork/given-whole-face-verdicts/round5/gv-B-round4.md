## For Ev

**Decision (likely).** One rule for every act that leaves several surface records on one. Each face that would move is read against a candidate record, over that face. The kept record is the first candidate, in written order, that every moved face reads Zero against. If none holds, the act refuses, the same in every order. An n-ary union decides this at its door before the fold; a fold step carries the decision and reads no carrier.

**Terms.** *Record*: a surface description faces wear. *Set*: the member faces the pairwise one-carrier verdicts chain together. *Kept*: the record a set ends on; a face that takes it *moves*. *Band*: at ε = 1e-9, up to ε is Zero, ε to 10ε is undecided.

**Worked body (run on today's code).** Three slabs with flush tops: C short and tilted 0.5ε per unit, A level, B level and 100 long. Of four member orders, two build, one ends in a refusal the README names a kernel defect, one panics (debug build). Under the rule A's record holds C and B, each over its own face, so every order builds the same body.

**Run and not run.** Run on today's code: the slabs, a plate with blocks at ±0.4 and ±0.9 of the band, a three-box chain, three walls through the merge, two slabs side by side. The rule itself is not built. Not run: curved carriers, a given tangency, the half revolve, a subtract, an intersect, a release build.

**Two things the rule needs from you beyond its own texts.**
1. **A DESIGN sentence the earlier rounds missed.** `[coincidence.booleans]` says a glue keeps "one fixed operand's description for a merged face (chosen by a fixed rule that reads keys, never values)". The rule above reads values to rule a record out, so that parenthesis changes with it. You were asked about exactly this on PR 6511 and answered "this looks good!". Its stated reason there was a peg glued into one segment of a two-segment bore, which built in one operand order and refused in the other. The rule above builds it in both. I would write: "(the first written that holds every face it takes: values rule a description out, and between two that hold the written order chooses)".
2. **Whether a union of two follows the same rule.** I say yes.
   - *Body, run today:* a short slab tilted 0.5ε per unit beside a level one L long gives one top face at L = 1, a refusal at L = 15, two top faces at L = 100. Under the rule: one top face at every L.
   - *Your words:* this is the tilt you asked about on PR 5737 ("wait, is the 0.4eps tilt refusing even wrong"), with your ruling "tolerance.epsilon should meter an angle in whatever way is required to make all geometry correct to within epsilon". The two-body reading still levers at a ball round both faces. A row for it has been open since 2026-10-02.
   - No words of yours change. The ball of both faces and the census of keys are agent text; the census is what your "this looks good!" on PR 6511 covered.
   - It can instead be put to you as its own question. The n-ary rule is sound without it, at the price of the refusal below.

**Differences I still hold.**
- **A set holding a pair the pass read apart.** The other two refuse it, because the union's rows cannot say both "apart" and "one record". Checked: a row cannot say "apart". Every relation a row can hold is a coincidence (`coincidence::Relation`; sure). So the rows hold nothing for that pair and nothing is contradicted. If a union of two follows the rule, I build it: the case then arises only when a third record is kept (two narrow strips meeting at a corner, each rolled 0.9ε per unit about its own long axis, on a level plate), and every face lies within 0.9ε of the plate's record. If a union of two keeps today's reading, I refuse with them: the pass and the door could otherwise read one pair of records oppositely.
- **T5's place:** before the turn sentence, after "…the least over all points is not owed". Where it stands, the next sentence's "A direction drawn between them" has nothing in T5 to point at.

**Withdrawn.** I asked to keep the kept rule's preference for a record also worn outside the set. PR 6511 gives its purpose: the peg in the bore. The rule above serves that purpose itself, so the preference has nothing left to do. Candidates go in written order.

**The texts.**
- **T1:** signed as the candidate, with the closure clause as "each with the faces joined to it by an edge across which the two wear one record". "Its member's faces that wear its record" would move faces far away that nobody read. That was built once (PR 6505), refused unions main builds, and was reverted with your approval on PR 6511. The apart clause stays only if a union of two is left as it is.
- **T2:** "…judged once, pairwise, before the fold (below); the door then decides the one record of each set of faces those verdicts chain (below), and the fold decides no carrier pair; …" and "a glue keeps the first listed member's description that holds every face of its set (a subtract's `from` is listed first)".
- **T3**, the clause whole:
  > **The kept record** is the first record, in the act's order, that every face the act would move onto it reads Zero against, over that face. The order is the order written: for an operator its members' list order, and a member's own records in its face order; for a merge, the run's face order; for a half revolve, the first cap's. An undecided reading passes a record over, and where no record holds the act refuses, whatever the order. One rule computes it for every act. Values only rule a record out: between two that hold, the order chooses. The copies of a cell the Boolean's result holds where two operands' copies meet — the lump's region, a seam's edges, a shared point — are the first-written side's (`boolean::glue::FIRST_WRITTEN`), and a kept face of the other side's record is moved onto it by the act.
- **T4:** signed. It replaces "The verdict is read once, over the decided faces and every moved face"; "the record left" becomes "the records left"; the Boolean bullet's last sentence ends at "…the record it was left on".
- **T5:** words signed; place as above. Sentence 3 stands.

**PR 7140, all unmeasured unless marked run.**
- *Builds today, might refuse:* a set face whose discarded part stands more than the band off the kept record; a face within a hair of ε, where the door's bound is looser than the write gate.
- *Builds today, changes shape:* the two-top-face body above (run today) becomes one face, if a union of two follows the rule.
- *Refuses today (run), would build:* the plate with blocks at ±0.9, the three-box chain, three bricks 0.6ε apart, three walls merged at 0.7ε per unit, the short slab beside one 15 long.

**Confidence.** The rule, and reading it at the door: likely. The DESIGN parenthesis has to change: sure. A union of two following the rule: likely. Building the apart pair then: likely. T5's place: likely.

## For the orchestrator

**P1: split, and the split is P2.** "An apart reading records no row" is sure by type: `coincidence::Relation` is `SameOriented`, `SameOpposite`, `OnCarrier`, `CommonFoot`, `Tangent`, `SurfaceTangent`, `RimJunction`, `Coaxial`, `SameRadius`, `AxesMeet`, `CoRuled`, `Meet`. None says apart. In `glue::decided_glue` an `Apart` or `TwoKinds` reading goes to `distinct(…)`, which glues a tangency or a junction or nothing. For the strips, the judgement's rows are the lower-cell rows at the corner, which stay true. I did not run it. So the rows test does not separate the sides. What separates them is whether one pair of records can be read twice at two extents; that is P2.

**P2: where the pair door's extent came from.**
- *The ball of both faces* predates every ruling cited. `work/hone/lever-a-declared-pair-by-its-contact-patch-not-both-whole-faces.md` (P2, open since 2026-10-02) files it as over-refusing, and its 2026-10-26 section measures the same lever on the plain pair boolean.
- *PR 5737, Ev's own words* (read on GitHub, read-only): "wait, is the 0.4eps tilt refusing even wrong", then "tolerance.epsilon should meter an angle in whatever way is required to make all geometry correct to within epsilon". Commit `3e1da7e374` wrote the bold sentence into `[tolerance.epsilon]` with an agent's gloss: the lever is "the reach at which the angle displaces the geometry it governs … the distance of each face's own points from the other's carrier for parallelism".
- *PR 6511* (fork log row 251). Ev: "i think the contents here match what has previously been agreed upon … but much of this is too detailed", then "this looks good!" to the trimmed form. What Ev approved: "a verdict decided from values moves only the faces it was read over" (containment; it does not ask for the kept side's face) and "(chosen by a fixed rule that reads keys, never values)". The orchestrator's comment of 2026-11-10 put the kept side to Ev as point 2, with the peg-in-bore reason. `[topo.one-record.boolean]`'s "over the two decided faces and every moved face" landed with the code (PR 6505) and was not put to Ev.
- That comment cites "your ruling on PR 5838" for "which one is arbitrary; the kernel keeps the first-written operand's". I did not find those words in PR 5838's comments.
- *Scope.* (iii) already contradicts DESIGN's parenthesis, and that parenthesis covers "a union, a cut or a meet" alike, so it cannot be reworded for sets of three and not two without writing two rules into DESIGN. A union of two is the same operator (DM4: "A union of two is `Union([a, b])`; there is no second spelling"). I would put it in the question. If it is split off, I sign: T1 with the apart clause, `.boolean` keeping its extent sentence, and T3 as an appended sentence with candidates in list order ("for every other act" in the census sentence), not with the census's choice first.

**P3: settled, one answer.** Written order, and the set's closure is `moved_closure`'s, by edges.
- *Two feet on one record, one on a plate:* the free foot is not edge-joined, is not read, does not move. Builds in every order.
- *The free foot far away and more than the band off the candidate:* the same. Under "every face wearing the record" the plate's record is ruled out by a face nobody moves, and the union can refuse. That is PR 6505's defect, point 1 of the 2026-11-10 comment on PR 6511.
- *Peg in a two-segment bore, by hand:* bore first, the bore's record holds the peg's face. Peg first, the peg's record must hold both segments; if it does not, the bore's record is next and holds. Both orders build.

**P4.** As in the Ev section. T4's phrase stands at the end of `[topo.one-record.boolean]`: "A face an earlier token moved keeps the record it was left on, so two verdicts never compose into one neither decided." The same phrase is in `ops.rs`, in `OneRecordTokens::act`'s doc. Under P2 as I hold it, `.boolean`'s census and extent sentences are rewritten to the rule; that is the pair door's text. `[topo.one-record.act]` does not change.

**Run this round.** Nothing on the probe. Read-only `gh api` on PRs 6511, 5737 and 5838 for Ev's comments.

**Not checked.** The half revolve. The step's own output merge reading distinct records inside a fold. How the set's record reaches the first step that needs it.
