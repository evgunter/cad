## For Ev

**Decision (likely).** One rule for every act that leaves several surface records on one: the union's fold, the merge's run, and a pair boolean's own glue. Each face that would move is read against a candidate record, over that face. The kept record is the first candidate every moved face reads Zero against. If none holds, the act refuses, the same in every member order. For an n-ary operator this is decided at its door before the fold; a fold step carries the decision and reads no carrier.

**Terms.** *Record*: a surface description faces wear. *Set*: the member faces the pairwise one-carrier verdicts chain together. *Kept*: the record a set ends on; a face that takes it *moves*. *Band*: at ε = 1e-9, up to ε is Zero, ε to 10ε is undecided.

**Worked body (run on today's code).** Three slabs with flush tops: C short and tilted 0.5ε per unit, A level, B level and 100 long.
- Today, of the four orders tried, two build, one ends in a refusal the README names a kernel defect, and one panics (debug build).
- Under the rule, C and B each read Zero against A's record over their own faces, so A's record is kept and every order builds the same body.

**Where I differ from the statement put to us, each with its test.**
1. **A set holding a pair the pass decided apart: do not refuse it**, provided a pair's own glue follows the same rule.
   - Then if the kept record is one of the two, the other face reads Zero against it, so the pass could not have read them apart. The case arises only when a third record is kept.
   - *Body:* two narrow strips meeting at a corner, each rolled 0.9ε per unit about its own long axis, on a level plate. The pair alone is two faces, rightly. On the plate's record every face lies within 0.9ε. A refusal there protects nothing: both strip records are retired, and an apart reading records no row (likely; read, not run).
   - If the pair's glue keeps today's reading, the refusal is needed: pass and door could then read one pair of records oppositely.
2. **Say outright that the pair boolean's glue is bound too.** *Run today:* a short slab tilted 0.5ε per unit beside a level one L long. L = 1 gives one top face, L = 15 refuses, L = 100 gives two top faces. Under the rule it is one top face at every L, on the level slab's record.
3. **Keep the kept rule's existing preference** for a record that is also worn outside the set, among records that hold. *Body:* a block with two feet on one record, one foot on a plate. Drop the preference and the free foot and the plate end on two records that a chain of verdicts calls one.

**The texts.**
- **T1: signed in substance, three changes.**
  - It replaces the paragraph's *first* two sentences; the last ("The vertex and edge identities a step decides…") stays. The heading becomes "One record per set of faces".
  - The apart clause comes out (point 1).
  - Its second sentence reads: "Before the fold the door picks each set's record by the kept rule (`[topo.one-record.kept]`): the first of the set's records that every other face of the set reads Zero against, over that face. A set none of its records holds refuses the union, in every member order."
- **T2: signed, with two additions.**
  - "earliest listed" becomes "first, in the kept rule's order", and "(a subtract's keeps `from`'s)" becomes "(a subtract's `from` is listed first)".
  - The same sentence's "the fold reads those verdicts through each face's member parents and decides no carrier pair again" is the false routing and becomes "the door then decides the one record of each set those verdicts chain (below), and the fold decides no carrier pair".
- **T3**, replacing the clause's first three sentences:
  > The kept record is the first record, in the act's order, that every face the act would move onto it reads Zero against, over that face. The order is the one record that alone is also worn by a face outside the faces the act leaves on one record, then the rest as written, the first-written side's first. An undecided reading passes a record over, and where none holds the act refuses. One rule computes it for every act. Values only rule a record out: between two that hold, keys choose.
- **T4: signed as** "A token is minted only from readings of the kept record against each record it retires, over each face that moves, so two verdicts never compose into one neither decided."
  - It replaces the clause's last sentence, "read once, over the decided faces and every moved face", which names the kept side's face too. "The record left" becomes "the records left".
  - The Boolean bullet's last sentence loses ", so two verdicts never compose into one neither decided".
- **T5: the words signed; the place differs.** Read where it stands, the next sentence's "A direction drawn between them" loses its "them". Put it before the turn sentence, after "…the least over all points is not owed": the general rule, then the corner as its case. Sentence 3 does not change.

**Unmeasured.** The rule is not built. Not run: curved carriers, a given tangency, the half revolve, a subtract, an intersect, a release build.

**Bodies that build today and would not, or would differ (PR 7140).**
- *Might newly refuse (not measured):* a set face whose discarded part stands more than the band off the kept record. Today nothing reads that part. Also a face within a hair of ε, where the door's bound is looser than the write gate.
- *Changes shape:* the two-top-face body in point 2 becomes one face.
- *Newly builds:* a plate with blocks at ±0.9 of the band, the three-box chain, three bricks 0.6ε apart, three walls merged at 0.7ε per unit.

**Confidence.** The rule and where it is read: likely. Point 1: likely. Points 2 and 3: likely. T5's place: sure.

## For the orchestrator

**Line by line.**
- (i) SIGN.
- (ii) SIGN. "That face" includes every face that moves with it (the same-record closure), each read over itself.
- (iii) SIGN, with "earliest listed" read as the kept rule's order (point 3 above). Where one member has two records in a set, their order is that member's own face order; T3's "as written" covers it.
- (iv) NOT signed as "refuses": point 1 above. It is conditional on (vi) reaching the pair's glue. If the other two hold the pair door at the ball of both faces, I sign the refusal instead.
- (v) SIGN, with one rider I could not check: the step's own output merge (`merge_coplanar_faces_unjoined`) reads adjacent pairs on distinct records at the step's extent today. For (v) to be true it joins only faces already on one record inside a fold.
- (vi) SIGN, and it includes the pair boolean's glue (point 2). For the merge's run "the act's order" is the run's face order.
- (vii) SIGN. Add `overlap::place`'s held point to the actors that take a use, and the half revolve's closure to the named unread mint if it proves unread.
- T1 to T5: as in the Ev section. T3 and T4 change what `[topo.one-record]` decides, so they wait for Ev with T1.

**Run this round** (my probe, same place, debug build, `Tol::witness()`): `pair <len> <slope>`, two slabs whose tops meet at x = 0, X on [-1, 0] tilted, Y on [0, len] level, both orders through `topo::nary_boolean`.
- `pair 1 0.5`: builds, 6 faces, one top record, the first listed's.
- `pair 15 0.5`: both orders refuse at the judgement, `Escalated`, `Coincidence(VertexOnFace, Moot)`, 7.5ε.
- `pair 100 0.5` and `pair 100 0.9`: build, 7 faces, two top records, tier 3 passes.
- Nothing else was run this round. The strips body and the two-feet body are by reading.

**Checked by reading this round.**
- DM4's paragraph has three sentences; the statement's "last two" would delete the one about step rows and keep the false one.
- `[topo.one-record.kept]` today is the census (`one_record::kept_of`: the one record alone worn outside, else first-written), which already differs from DM4's "earlier listed". T2 and T3 above make the two agree.
- `kept_of`'s doc gives the reason it reads no value: "it cannot choose by rounding between two descriptions in band of each other". T3's last sentence keeps that: values exclude, keys choose.
- The census's preference for a record worn outside has no stated reason I could find (commit `f8fbcfe3f9`, "Ruling 3"). Point 3 is my reading of what it protects; T3 keeps its words and adds no reason.

**Not checked.** Whether any row of a pair judgement presupposes two surfaces (point 1 rests on "an apart reading records no row", from `glue::decided_glue`). The half revolve. How the set's record reaches the first step that needs it (my round-2 note stands, unsure).

**An alternative to point 3, not proposed:** let a record move whole, every face wearing it and not only the adjacent closure. Then no record is split and the preference is unnecessary. It changes `[topo.one-record.token]`'s moved set, so it is a separate question.
