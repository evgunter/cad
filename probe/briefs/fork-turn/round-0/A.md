## For Ev

**Recommendation (likely).** This is one question, not two. Today the drive answers it in the wrong order, and the tree holds a node's record three different ways. The fix:
1. **One record per node**: its standing, every decision (choices and checks) and every mark, kept whether the node built or failed. One comparison function reads it; the drive, the resolver and the parity test all call that function.
2. **The comparison reads what steers first**: the choices and their marks. A check is read only where every choice agrees. Each reader takes from the comparison the part its sentence can say.
3. **Separable, and it changes what E6 compares, so it needs your sign-off**: the certificate should compare that same record, marks included. Today it compares decisions without marks.

**Premise check.** The brief asks whether this is "two questions, one question answered wrongly, or a record that does not hold what the question needs". It is all three, each in a different place:
- **Answered wrongly (sure).** The drive reads the whole record first and reads choices only as a fallback. When a check turns and a choice turns later in the record, it names the check. By the tree's own definition (`k_stats::Role`), a check "can only make the node refuse" and steers nothing past itself. So the choice is what took the leaf to another build. The resolver names the choice, and the resolver is right.
- **A record that does not hold it (sure).** "A node's record" exists in three shapes:
  - `VerdictVector`: decisions only, no marks; a failed node's row is empty. This is what certification compares.
  - `record_in`: decisions and marks, failed nodes included. The drive names turns from this.
  - `path_in`: decisions and marks, built nodes only. The resolver reads this.
  So the drive certifies a leaf whose marks differ, yet `vdiff`'s own module docs say equal decisions with different marks are "decisions about two different pairs". And the resolver cannot see a turn at a node that failed.
- **Two questions (partly).** The drive asks "which decision shows this leaf is not the witness's build". The resolver asks "which decision made this name go". They differ in only one place: a check that turned while both runs built the same thing. That is evidence for the drive (the record differs) but cannot be why a name vanished, since nothing built differs because of it.

**The final state.**
- `Record { standing, decisions, marks }` is held per node by every evaluation, failed nodes included. This also closes the filed row `a-failed-nodes-record-and-a-built-nodes-are-two-sets-of-fields`. `path_in` goes away, and so does the drive's duplicated walk.
- `compare(old, new) -> NodeDifference` has three parts:
  - `standing`: the node's standing in each run (built, failed, poisoned, absent).
  - `steer`: the walk over choices and the marks they read. It is one of `Agree`, `Turned(flip)`, or `Parted(mark | step | ended)`. "Turned" means the same predicate answered with the other sign after an identical stretch. "Parted" means the walks diverge some other way, at that step.
  - `checks`: the same walk over checks and their marks, present only where `steer` is `Agree`.

What each reader says, case by case (D = the drive's refusal evidence, R = the resolver's reason for a vanished name, T = the parity test's pinned entry):

| case | D | R | today |
|---|---|---|---|
| choices agree, one check turned, both built | `FlipCrossing` naming the check (role Check) | no flip (a check cannot remove a name) | same |
| check turns, a choice turns later | the **choice** | the choice | D names the check |
| decisions agree, a mark differs | refused as `Parted` at the mark | `Parted` (mark) | D **certifies**; T sees no difference |
| one record ends, the other goes on, both built | `Parted` with the step the walk ended at | nothing named (N5's ladder goes on) | same |
| node failed after a turned choice | `FlipCrossing` naming it, standing built→failed | **the turn**, at that node | R: no flip (`path_in` holds nothing) |
| node failed on a check the witness answered otherwise | `FlipCrossing`, the check, built→failed | the node's failure, not a flip | same in D |
| node failed after no turn | `Unsettled::Failed`, bisect (unchanged) | standing difference only | same |
| `[p+, p−, …]` against `[p−, …]` | below | below | read as a flip of `p` |

T prints the `NodeDifference` of the first node that differs. Its question is "are the records equal", marks included.

**The same-named skip (likely).** It is not fixed by giving each decision a subject. Lining the two records up by position is sound only if every branch that decides *what is enumerated* leaves a mark, and that is already the design: `mark_candidates` / `mark_outcome`. The gap is the open residue of unmarked filters (`work/doctail/hand-written-box-filters-steer-the-first-turn-unmarked.md`). Between the two arithmetics, the parity rule catches a skip at the nominal. Across an edit or a wider box, only a mark does. A subject attached to every verdict would duplicate what marks already carry.

**Ratified text.**
- E6's "where a decision is answered with the other definite sign it is `FlipCrossing`, that decision named" (written in the commit Ev ratified via `[ev]` PR 7700 after seven rounds; the wording is agent-written). Point 2 satisfies it as written. I would add one sentence so it cannot drift again: "the decision named at a node is the first choice that turned; a check, only where every choice agrees". That binds future work, so it waits for you.
- E6's "the verdict vector matching". Point 3 makes the compared record include marks. **Pros:** a `mark_outcome` test such as the blend's thresholds steers what is built and is logged only as a mark, so today a leaf whose blend took another branch with equal decisions afterwards can certify. "Takes the nominal build's decisions" is not shown when the marks differ. **Cons:** it may refuse leaves that certify today. Measure it before you rule. It is reversible: the change sits in the certificate's comparison only. (likely; no such leaf has been measured)

**Confidence.** Steering-first order: sure. One record type: sure. Marks in the certificate: likely, pending that measurement. The resolver saying nothing when only a check turned: likely (not traced where a minting node fails on a check).

## For the orchestrator

- `NodeRecord` in the brief is `geom_core::sym::NodeRecord`, the symbolic tier's registry record, not a decision record. I assumed the brief meant "a node's record" in general. Nothing here touches it.
- Off the question, to file: `vdiff::diff_verdicts`'s doc says "a node logs the same passes at every scalar". M13b and the corpus table contradict that (`pose_unit_norm` at `f64` only; the four `AtRestPolicy` lanes that exist at one scalar only). The doc is false today.
- Off the question: `VerdictVector::of` gives a failed node an empty `verdicts` row. The drive does not care, because the witness must build, so a failed leaf node already differs in standing. A future consumer comparing two vectors that both failed would see equal rows. One record type removes this.
- Checked: PR 8455's body (the order of `turn_at`, `record_in`, the measured differential: two flips named a check, `dihedral_sign`, each beside a choice that turned, so case 2 occurs); E6's provenance (`f7e30a54c1`, "ev:" commit, PR 7700, agent-drafted and approved by Ev). Not checked: how the resolver reports a name whose minting node now fails (I assumed it is not `Vanished`); whether any driven leaf today has equal decisions and different marks.
- Measurement for point 3: re-run PR 8455's two-tree differential with a certificate that includes marks, and count the leaves that move from certified to `Parted`.
- What the implementer changes: in `turn_at`, swap the order (choices, then checks only where the choices agree); switch `diff_verdicts` and the parting rung to `record_in`; have the parity test call the shared comparison. These are the steps from today's tree to the final state; point 3 waits on Ev.
