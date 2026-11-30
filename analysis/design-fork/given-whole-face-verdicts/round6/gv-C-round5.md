## For Ev

**Decision (likely).** One rule for every act that leaves several surface records on one: a union of any number of members (two included), the merge's run, and the half revolve.
- Each face that would move, together with the faces joined to it by an edge across which both wear one record, is read against a candidate record, over that face.
- The kept record is the first candidate in written order that every such face reads Zero against. If none holds, the act refuses, the same in every order.
- An n-ary union decides this at its door before the fold. A fold step carries the decision and reads no carrier.

**Worked body (run on today's code by another report).**
- *Three slabs:* C short and tilted 0.5ε per unit, A level, B level and 100 long. Today their four orders give two builds, one kernel-defect refusal and one panic. Under the rule, A's record holds C and B, so every order builds the same body.
- *Two slabs:* a short tilted slab beside a level one L long gives one top face at L = 1, a refusal at L = 15, and two top faces at L = 100. Under the rule there is one top face at every L.

**Run and not run.** I ran nothing. I read the tree and, read-only, PR 6511's thread. Another report ran today's code. Not run: the rule itself (it is unbuilt), curved carriers, a given tangency, the half revolve, a subtract, an intersect.

**Q1: candidates in written order alone. I drop the "worn outside" preference I held last round.**
- *(b) No body separates the two rules on build or refuse.* For each candidate, the faces read are fixed by that candidate: the faces not on it, plus their edge closure. So whether a candidate holds does not depend on the order in which candidates are tried. A preference only reorders candidates, so both rules build exactly when some record holds. They differ only in which record is kept.
- *(a) Peg glued into one segment of a two-segment bore.*
  - Bore listed first: the bore's record holds the peg's face, and both rules keep the bore's record.
  - Peg listed first, written order: the peg's record is kept if it holds the glued segment and its edge closure; otherwise the bore's record is kept.
  - Peg listed first, with the preference: the bore's record is kept.
  - Every outcome builds, with all geometry within ε. With the peg's record kept, a bore segment not edge-joined to the moved one stays on the bore's record. `[topo.one-record]` already allows that: "a face the token does not move keeps its record".
- *(c) DESIGN `[operations.operators]` describes written order alone:* "the written order decides **only** which description a glued face keeps". A key preference is a second decider, which that sentence rules out.
- *(d) The preference is definable before the fold* (keys on the member bodies), but it costs a census per set. What it buys (not splitting a record worn far away) is nothing a ratified sentence asks for.

**Q2: DESIGN `[coincidence.booleans]`'s "(chosen by a fixed rule that reads keys, never values)" changes. I sign the proposed wording, with one word changed:**
> (the first written that holds every face moved onto it: values rule a description out, and between two that hold the written order chooses)

- *What you approved* ("this looks good!", PR 6511, 2026-11-12): that parenthesis. It replaced your PR 5838 ruling, "which one is arbitrary; the kernel keeps the first-written operand's".
- *The reason you were given:* with the extent fix, keeping the first-written record made the peg in the bore build in one operand order and refuse in the other.
- *Why that reason no longer needs the key rule:* under (iii) a record that does not hold is passed over, so the peg builds in both orders (above). The new wording is your PR 5838 ruling again (first written), except where the first-written record does not hold.
- *What is lost, and how to test it:* "never values" kept a borderline reading from changing which description survives. Now a record whose reading sits at the edge of the band can, under a tiny perturbation, be passed over for the next one. Both results are within ε. Only the description kept differs.

**Texts (all signed, written-order variants).**
- **T1:** as written.
- **T2:** as written, with "a glue keeps the first listed member's description that holds every face of its set (a subtract's `from` is listed first)".
- **T3:** the first variant, as written. Its sentence on copies stays.
- **T4:** as written.
- **T4b:** as written. With the census gone, "the two decided faces" leave the extent, and the bullet's census sentence is rewritten to `[topo.one-record.kept]`.
- **T5:** as written, before the turn sentence.
- **T6:** as above.

**PR 7140 (unmeasured unless marked run).**
- *Refuses today, would build (run):*
  - the plate with blocks at ±0.9ε;
  - the three-box chain;
  - three bricks 0.6ε apart;
  - three walls merged at 0.7ε per unit;
  - the slab pair at L = 15.
- *Would change shape:* the slab pair at L = 100 (run), from two top faces to one; and some glued faces would now keep the first-listed member's description where the census kept the other.
- *Builds today, might refuse:* a set face whose discarded part stands more than the band off the kept record.

**Confidence.**
- The rule and where it is read: likely.
- Written order alone: likely.
- T6 wording: likely.

## For the orchestrator

- **Q1: settled to written order.** The test is (b)'s argument: holding depends only on the candidate, so a preference only reorders candidates and cannot change build or refuse. The preference report called it "harmless but not required"; I agree it is not required, and (c) makes it contrary to the DESIGN sentence. Its keys have no stated reason beyond PR 6511's peg, which admissibility now serves.
- **Q2:** PR 6511's thread is as the other report says (the orchestrator's 2026-11-10 comment, point 2; Ev's 2026-11-12 "this looks good!"). I did not verify the PR 5838 quote either.
- **Also changes:** `one_record::kept_of`'s doc ("it cannot choose by rounding…") changes with T3; it is code-adjacent text, not a decision. `OneRecordTokens::act`'s doc carries the "never compose" phrase too.
