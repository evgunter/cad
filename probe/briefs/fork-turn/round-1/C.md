## For Ev

**Recommendation (likely).** Compare a node's two records once, in one function in `resolve/vdiff.rs`, and have every reader project from that one comparison. A choice is a decision whose other answer can change what a node builds; a check is asked of what was built and steers nothing. The comparison has three parts:
- **The path** (today's `first_turn`). It walks the choices and the candidates handed to choices, and gives the first difference: `Agree`; `Turned`, a choice answered with the other sign; or `Parted`, at a mark, at two different steps, or where one path ends.
- **The checks on the shared stretch.** These are the checks, and the candidates checks examined, that come before the path's first difference (the whole record where the path agrees). They are compared in order, and every check answered with the other sign is listed, until the two check sequences fall out of step; that parting is kept too. Because checks steer nothing, both runs asked them of the same partial build, so this stretch lines up step for step.
- **The standings**: each run's outcome. A failed node's record is read as it stands (`record_in`), and `path_in` goes.

What each reader takes:
- **Drive (a refused leaf's evidence).** It names every turned decision: the path's choice and the turned checks, each with its role. If none turned, the leaf is `Parted`. A failed node with no turn still bisects, as today.
- **Resolver (why a name vanished).** It reads the path only, because a check cannot change what is named. It reads failed nodes too.
- **Parity test.** It certifies by vector equality (E6), and it names any difference through the same comparison instead of its own walker.

Per case, final state:
1. Every choice agrees and one check has the other sign: the drive names the check (as today); the resolver names nothing (as today). These are two questions with two right answers.
2. A check turns, and later a choice turns: the drive names the choice and the check (today it names the check alone and drops the choice, which is where the leaf left the nominal's branch). The resolver names the choice. Worked example: the witness records `c:0 (check), x:+, y:+`; the leaf records `c:+ (check), x:−, z:+`. The drive names `x` and `c`; the resolver names `x`.
3. Decisions agree and a mark differs: the certificate holds no marks, so the leaf certifies and the drive is never asked. For a choice's mark the resolver says `Diagnosis::Parted`, as today.
4. One record ends where the other goes on: this is a parting, not a turn, in every reader.
5. The node failed in one run: a turned choice, or a turned check on the shared stretch (a check that made the node refuse), is named by the drive. The resolver now sees the choice. If nothing turned, the drive bisects (`Unsettled::Failed`), as today.
6. Same-named skip (`[p+, p−, …]` against `[p−, …]`): the record lacks what is needed. The repair is to mark the unmarked filter (the open row `hand-written-box-filters-steer-the-first-turn-unmarked`), not to give each decision a subject. Until then, a misread turn turns a kernel defect into refused mass in the drive.

**`Parted` should say what parted.** Today `step` means three different things. Make it `Parted { node, at }`, where `at` is one of: the path's parting (with the query's site for a mark), the checks' parting, the standings alone, or no record in one run. (likely)

**Marks stay out of the certificate (likely).** If a test steers what is built and is logged only as a mark, that is a decision recorded with the wrong role. The repair is to log it as a choice. Comparing marks instead would refuse sound leaves wholesale: an interval leaf's threshold tests (for example the blend's `blend_reach_cell_clear` meter) answer differently from the `f64` witness at every wide cell while every decision still agrees.

**Ratified text.** One line changes: E6's signature `Parted { node, step }` becomes `Parted { node, at }`. That text was agreed through `[ev]` PR 7700 (commit `f7e30a54c1`, an agent-drafted answer after seven rounds), so it waits for you. The no-flips clause, "a decision answered with the other definite sign … that decision named", already covers naming every turned decision, so it stays as written.

**Reversibility.** High: the comparison is a pure function of two records, and the gate is unchanged.

## For the orchestrator

1. **Case 2.** Now: the choice and every turned check on the shared stretch (I first said the first check only; I moved to B's position). What moved me: `FlipEvidence` already lists every turned decision across nodes, so a cap of one per node was arbitrary. Against A's "the choice alone": a check on the shared stretch is a decision answered with the other definite sign, which E6 says is named. Dropping it rewrites the clause to save a line of evidence.
2. **The checks' part.** Now: the stretch before the path's first difference (where I started, and B's position). A's "only where the choices agree throughout" contradicts A's own table. A failed run's choice walk is a prefix of the witness's, so the path is `Parted(Ended)`, not `Agree`; by A's rule the checks' part would be absent, yet A's table names "the check" for a node that failed on a check. The stretch rule gives that answer; A's rule does not.
3. **Marks in the certificate.** I checked A's example in the tree. `sweep/src/blend/reach.rs` `sure`/`sure_below`/`fine` and `surgery.rs` `strip_reading` (classifications into Inside, Crossing and Bound, steered only by marked thresholds):
   - Crossing returns `Err` (the standing differs).
   - Inside logs a `classify` of `decision` and takes the ring.
   - Bound logs no `classify`.
   
   So in this example every branch shows in the decisions or the standing, and the certificate catches it. I found no branch that changes the build with decisions and standing both equal, though I did not search the whole tree. A's claim "a leaf whose blend took another branch with equal decisions can certify" is unshown. If such a branch exists, it is a defect of the certificate independent of this fork, and the repair is "log it as a decision": `Role` already defines a choice as "another sign can change what the node builds". Comparing marks also fails on the metering marks (`CELL_CLEAR`, `METERED`), which steer work and not the build, and which differ between an interval leaf and the `f64` witness almost everywhere.
4. **What `Parted` carries.** Moved to B's position: a typed `at`, not `step`. The argument is that today's `step` carries three meanings, and a name should say one thing.
5. **Ratified text.** E6's signature line only (B). Against A's added sentence ("the decision named is the first choice; a check only where every choice agrees"): it binds the reading I argue against in points 1 and 2.

**Answered, of my first report.** My case 5, "failed after no turn → `Parted`", was false. `classify_replay`'s failure arm settles a failed node only where `turn_at` reads a turn; otherwise it is `Bisect { Unsettled::Failed }` (B and A both had this right; checked in `drive.rs`). My case 3 framing also gave the drive a role it never has there (B's correction stands).

**Still stands, of my first report.** The two-part reading with the checks cut at the path's first difference; the resolver reading the path only; `VerdictVector::of` giving a failed node an empty row (A independently agrees).

**Checked and found false or unshown in the others.**
- A's case-3 row, "D certifies; T sees no difference" as today's defect: that rests on the marks claim, which is unshown (point 3).
- B's claim that the resolver cannot reach a failed node through a vanish: I did not refute it. I accept that it holds for the path and for new-document ancestors. Families (`Members`) and old-only ancestors remain unchecked, as B says; `record_in` covers them either way.
