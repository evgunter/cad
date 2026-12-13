## For Ev

**Recommendation (likely).** Compare a node's two records once, in one function, and have each reader take the part it needs. The certificate stays as E6 has it: decisions compared exactly, marks not compared.

Terms. A *choice* can change what a node builds. A *check* is asked of what was built and can only make the node refuse. A *mark* records which candidates a pruning query handed on, or how an unlogged shortcut test answered. A *parting* is a difference that is not one decision answered with the other sign.

**The comparison**, over one record per node (a failed node keeps the record it made before failing):
- **Branch**: the first difference along the choices and the choices' marks. One of: agreement; a choice answered with the other sign; or a parting (a mark, another predicate, one record ending).
- **Checks**: the checks and the checks' marks before the branch's first difference (the whole record where the branch agrees). On that stretch both runs asked the checks of the same partial build. Every check answered with the other sign is kept, each distinct (predicate, sign from, sign to) once. Reading stops where the two check sequences fall out of step, and that parting is kept too.
- **Standings**: each run's outcome for the node.

**What each reader says:**

| case | drive (a refused leaf's evidence) | resolver (why a name vanished) |
|---|---|---|
| choices agree, a check has the other sign | `FlipCrossing`, the check (as today) | nothing at this node |
| a check turns, a choice turns later | the choice first, then the turned checks (today: the check only) | the choice |
| decisions agree, a mark differs | certifies (as today) | parting at the query, for a choice's mark |
| one record ends, the other goes on | `Parted` | nothing named |
| failed after a turned decision | `FlipCrossing` naming it, standing built→failed | the turned choice, now visible |
| failed, nothing turned | bisect (as today) | the standing |

The parity test passes on equal decision vectors (E6) and names any difference through the same comparison.

Worked example. Witness `[a+ choice, r+ check, s+ check, b− choice]`; leaf `[a+, r−, s−, b+]`. Today the drive names `r` alone. Recommended: `b`, then `r` and `s`. The resolver names `b`.

**`Parted` says what parted.** Today `Parted { node, step }` holds a `step` with three meanings. It becomes `Parted { node, standing, at }`, where `at` is one of:
- the branch's parting (with the query, for a mark);
- the checks' parting;
- the records agree and only the standings differ;
- no record in one run.

**Marks stay out of the certificate.** A marked test's answer depends on the box's width by construction, so comparing marks would refuse leaves that build exactly what the witness builds. A marked test found to change the build while every decision agrees is a choice logged as a mark: the repair is to log it as a decision, and it would be a defect of its own.

**The same-named skip** (`[p+, p−, …]` against `[p−, …]`, because a filter skipped a decision without marking): repair it at that filter (the open row on unmarked box filters). Do not add a subject to each decision.

**Ratified text.** One line changes: E6's signature `Parted { node, step }`. It came in through your PR 7700, so it waits for you. The no-flips clause ("a decision answered with the other definite sign … that decision named") stays word for word, and it already covers naming every turned decision.

Confidence: one comparison read as branch and checks, sure. The drive naming the choice first, sure. Every distinct turned check, likely. `Parted`'s shape, likely. All of it is reversible: the comparison is a pure function of two records and stores nothing.

## For the orchestrator

**The one point: every distinct turned check on the shared stretch, not the first only.** I hold this for an argument, not for the count.

- **Who reads the checks named at a node**, checked in the tree:
  - `render_reason`, the goldened text: it prints every turn.
  - Tests (`docm9_range`, `m10_3`): they collect predicate and signs.
  - `contained`: reads only the class, not the turns.
  - `range`'s `kind`: reads standings, not turns.
  No reader picks out the first check or acts on its position. So "the first" earns nothing a later turn lacks. The first choice is privileged because past it the runs build different things and nothing lines up. Nothing like that holds for checks: on the shared stretch every check is asked of the same partial build. That is the property all three of us now lean on.
- **Is a later check asked of the same partial build after an earlier check turned? Yes.** A check steers nothing: either the node refuses, and the record ends there, or the build goes on unchanged. So a cap at one per node is arbitrary in the same way C found it arbitrary across nodes.
- **What the second and later checks give a reader that the first does not:** the other questions whose margins cross zero inside the leaf (`r` and `s` in the example). That tells the user, and a test, which margins to tighten. The first alone tells them one.
- **B's argument (no subject, so repeated turns of one predicate cannot be told apart) is true, and it argues for dropping repeats, not for dropping the rest.** Nothing in the evidence or its readers tells two turned `dihedral_sign` checks at one node apart, so five equal entries state one fact five times. Keep each distinct (predicate, from, to) once. Distinct predicates are distinct facts, and the first-only rule drops them.

**`Parted`:** I keep `standing` as its own field, with `at` saying where the records part. A parting at the branch's end with built→failed is a different fact from the same parting with both built. C's form can say this only when the records agree in full.

**What moved me in earlier rounds** stands as I reported in round 1: C's and B's stretch rule, which my "only where the choices agree" got wrong on a failed node (B and C are right about that contradiction); and marks out of the certificate.

**Checked and found unsupported in the replies:**
- B says my parity-test question ("are the records equal, marks included") is not E6's rule. That is correct; I withdrew it in round 1 along with marks in the certificate.
- My `diff_verdicts` doc claim ("a node logs the same passes at every scalar" is false) still stands unrefuted: M13b names `pose_unit_norm` at `f64` only. It is to be filed.

Nothing in B's or C's replies did I find false beyond what is above.
