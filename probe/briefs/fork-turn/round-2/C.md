## For Ev

**Recommendation (likely).** "What turned at this node between two runs" should be computed once, by one function, and the drive, the resolver and the parity test should each read the part their question needs. The certificate stays as E6 has it: decisions compared exactly, marks not compared.

Terms. A *choice* is a decision whose other sign can change what is built. A *check* is asked of what was built and can only make the node refuse. A *mark* records which candidates a pruning query handed on, or how an unlogged shortcut test answered. A *parting* is a difference that is not one decision answered with the other sign.

**What the comparison holds.** It reads one record per node, and a failed node keeps the record it made before failing. There is one way to get that record; `path_in` goes, and `VerdictVector::of` reads the same record.
- **Branch.** The first difference along the choices and the marks the choices read: a choice answered with the other sign, a parting, or agreement. Today's `first_turn`, unchanged.
- **Checks.** The first difference along the checks and the marks the checks read, over the stretch before the branch's first difference (the whole record if the branch agrees). Both runs asked those checks of the same partial build. It has the same type as the branch, with one rule for both: read to the first difference and no further.
- **Standings.** Each run's outcome: built, failed, poisoned or absent.

**What each reader says:**

| case | drive (a refused leaf's evidence) | resolver (why a name vanished) |
|---|---|---|
| choices agree, one check has the other sign | `FlipCrossing`, the check, role Check (as today) | nothing at this node (as today) |
| a check turns, a choice turns later | the choice, then the check (today: the check only) | the choice (as today) |
| decisions agree, a mark differs | certifies (as today) | parting at the query, for a choice's mark (as today) |
| one record ends, the other goes on | `Parted` | nothing named; later rungs speak |
| failed after a turned decision | `FlipCrossing` naming it, standing built→failed | the turned choice (today dropped) |
| failed, nothing turned | bisected as a failure (as today) | the standing |

Worked example. The witness records `[a+ choice, r+ check, b− choice, …]` and the leaf `[a+, r−, b+, …]`. Today the drive names `r` alone, which is a check that steered nothing. Recommended: `b`, where the leaf left the witness's branch, then `r`. The resolver names `b`, so both name the same decision first. The parity test passes on equal decision vectors (E6) and names any difference through the same comparison.

**`Parted` says what parted.** Today its `step` has three meanings. It becomes `Parted { node, at }`, where `at` is one of:
- the branch's parting, of a stated kind;
- the checks' parting;
- the standings alone, carrying the two standings;
- no record in one run.

**Same-named skip.** One run logs `[p+, p−, …]` and the other `[p−, …]`, because an unmarked filter skipped a decision. The fix goes at that filter, which must mark (open row: hand-written box filters). A decision gets no subject field. Until the filter marks, a misread turn is a `FlipCrossing`, which the drive's containment check counts as proof.

**Marks stay out of the certificate.** The marked shortcut tests (the blend's `sure`) answer by box width, so a leaf can take another route and still decide exactly what the witness decided. If a marked test is ever found to change what is built with every decision equal, it is a decision and gets logged as one, as its own repair.

**Ratified text: one line.** E6's `Parted { node, step }` becomes the shape above. It came in through your `[ev]` PR 7700, so it waits for you. The no-flips clause ("a decision answered with the other definite sign … that decision named") stays word for word.

**Confidence.**
- sure: one comparison with two parts; today's drive is wrong when a check turns and a choice turns later; the resolver reads choices only.
- likely: the first check only; the `Parted` reword; marks out.
- Reversible: the comparison is a pure function of two records.

## For the orchestrator

Your reading of the agreed points matches mine.

**The one point: first check difference only. I am moving back to it**, on two arguments, not on the count of reports.

1. **Nothing reads the second and later checks for anything the first does not give.**
   - `drive::contained` reads only the variant (`FlipCrossing` against `Parted`).
   - The rendering (`drive.rs`, the loop over `flipped.turns()`) prints each turn.
   - The tests compare the list.
   
   A `Turn` is (node, role, predicate, from, to) with no subject. So two turned `dihedral_sign` checks at one node are two equal-looking lines, and neither a user nor code can tell them apart or act on either. The first check already makes the leaf refused and names what turned.
2. **The later entries are weaker evidence than the first, and the role does not promise they line up.** `Role::Check` promises that a check cannot change what is *built*. It does not promise that it cannot change which *checks* follow. `k_stats::checking` says a decision inside a check scope "only feeds that check", so a validator whose inner reading turned can take another route through its own later readings. The build is shared, but the check sequence after a turned check can shift. Under a shared predicate name, that shift is case 6 again, inside the checks. Only the first check difference has an identical prefix behind it. That is exactly why the branch reads to its first difference and stops, and the checks should obey the same rule, which also gives `branch` and `checks` one type.

**What answered my round-1 argument.** I had argued that `FlipEvidence` lists every turned decision across nodes, so a cap of one per node was arbitrary. That is answered. Across nodes, each entry has its own node, and each is the first difference with an identical prefix behind it. A per-node list past the first difference has neither property.

**Still stands from mine.**
- A's "choices agree throughout" rule fails its own failed-on-a-check row (B made the same point).
- The marks audit in the blend (`strip_reading`, `settle`): every branch there shows in decisions or standing. No counterexample was found, though the audit did not cover the whole tree.

**Smaller point.** `Parted { node, at }`, with the two standings inside the `at` variant for standings alone. In the other variants the standings are equal, or else the node's evidence already holds them (`FlipEvidence.standings` beside a flip). A separate `standing` field on `Parted` would hold the same fact twice. I am not strongly held on this.

**Checked in the others.** A's withdrawal of "marks in the certificate" agrees with what I found. B's count of `mark_outcome` callers I did not recount. A's note that PR 8455's body does not show the check-then-choice case occurring: I did not read the body, so the worked example above is constructed, not observed.
