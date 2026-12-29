# Correspondence coding: PR 12163 at c299c16d7ef, reviews A and B

Read: A.md, B.md, rule 6, and at the frozen head `growth/apart.rs`, `growth.rs`, `sweep/src/blend/grown.rs`, `geom-brep/README.md` (excerpts).
Nothing was run. Rule 6(e), fair pair: neither report says it was cut short; relaxations and glimpses are for the orchestrator to confirm. It decides nothing here, as every row fails (a) first.
"Raised (unlabelled)": said in the report outside its findings list. Rule 6 counts a mention at any severity as raised.

## Labelled findings

| # | Finding | A | B | Coding | Class | Demonstrated by execution | Tally |
|---|---|---|---|---|---|---|---|
| 1 | Sound fillets near a fold, which built before, are now refused `Undecided` (`room` spends its cap); not disclosed in PR, docs or tracker | MINOR (1; also style 1, deviations) | not raised; asserts the opposite | UNILATERAL A | code (with a doc part) | Yes, A: `fillet_edges` on a pipe 10 / rod 3 body at 13.8 mm, builds with the call skipped and refuses with it; pose table | No: (a), MINOR |
| 2 | Behaviours of the reading and its wiring that no row pins | MINOR (2; ten faults) | MINOR (2; three groups) | BILATERAL, same severity | test-gap | Yes, both: planted faults that stayed green | No: (a), bilateral, no MAJOR |
| 3 | The reading runs without first testing the chord, so a growth told `ContactsMeet` can now be told `Undecided` | NOTE (3) | not raised; asserts no stop changes | UNILATERAL A | code | No, by inspection | No: (a), (d) |
| 4 | Cost near a fold is far above the PR's figures | NOTE (4) | MINOR (3) | BILATERAL, severity diverges | claim (performance) | Yes, both: timings; B also cut counts | No: (a); (b) if read as claim only |
| 5 | The mug row is moved to dispatched on `canal/mug` in this diff | NOTE (5) | NOTE (7) | BILATERAL | doc (tracker) | No, read in the diff | No: (a), (b), (d) |
| 6 | `joined` takes two stretches at a seam for one run, though parts overlap by a lap; the written argument does not cover it | not raised; asserts the step holds | MINOR (1) | UNILATERAL B | code (argument gap; no wrong answer shown) | In part, B: probe on a real layer shows the laps and `joined` true; no touching pair wrongly cleared | No: (a), MINOR |
| 7 | At a fold low end exactly equal to `escalate`, `grow` skips the check and `judged` passes the growth | not raised; asserts no carve skips the check | MINOR (4) | UNILATERAL B | code | No, by inspection | No: (a), (d) |
| 8 | The reading is against nought, not the band; walls thinner than ε pass | not raised | NOTE (5; also deviations) | UNILATERAL B | contract-API | No, by inspection | No: (a), (d) |
| 9 | Hosted CI ran no test on this commit (draft) | raised (unlabelled, "Runs") | NOTE (6) | BILATERAL | claim | Observed in the check-runs, both | No: (a), (b) |
| 10 | PR says 14 unit tests, the `growth::` filter gives 12 | raised (unlabelled, "Runs") | NOTE (8) | BILATERAL | claim | Yes, both: ran the filter | No: (a), (b) |

What row 2 holds:
- Both: the first round skipping a self-pair; a self-pair's two halves not read against each other; `never` true for every pair in `grow`; the reading not run at all from `grown_ball`.
- A only: `room` keeping one half after cutting stations, or sizes (A calls these the most important); `clear` ignoring `joined`; slack in "square to the path" and in "between the contacts"; the first layer not handed on.
- B only, called harmless by B: open edges skipped; the `fold > escalate` gate.

## Style points

| # | Point | A | B | Coding | Class |
|---|---|---|---|---|---|
| S1 | Two readings of the room before the fold (`turned`, `read::ball`), only one with the kind's bound | 2 | ★ | BILATERAL | code |
| S2 | `halves` repeats `region::halved` (B adds `bracket_mid`) | 3 | yes | BILATERAL | code |
| S3 | An unwrapped line on the module page of `apart.rs` | 5 | yes (line 15) | BILATERAL | doc |
| S4 | The page's argument is too short: why a first size exists, and the plane or sphere case | 6 | yes (two bullets) | BILATERAL | doc |
| S5 | `never` / `Run.never` / `known`: several names for one fact, and a field a flat never reads | 7 | yes | BILATERAL | code |
| S6 | `of_itself` spells out `Region::radii` | 4 | no | UNILATERAL A | code |
| S7 | `room` cuts the wider in metres, not what narrows the reading | 8 | no | UNILATERAL A | code |
| S8 | README "from their distances alone" is not true of the plane or sphere case | 9 | no | UNILATERAL A | doc |
| S9 | Layers recovered by float equality of `rho`, size from the first part | no | ★ | UNILATERAL B | code |
| S10 | Heading "Pairs of supports that have none" over-claims for its third bullet; the README repeats it | no | yes | UNILATERAL B | doc |
| S11 | `bows` returns `(bool, bool)` | no | yes | UNILATERAL B | code |
| S12 | `match known { true, false }` | no | yes | UNILATERAL B | code |
| S13 | The hull in `clear` by three closures | no | yes | UNILATERAL B | code |
| S14 | `BALL_WORK`'s comment is stale; a separate cap beside it (also in B's deviations) | no | yes | UNILATERAL B | doc |
| S15 | "Clear of nought" means `> escalate`; `Growth` could carry it | no | yes | UNILATERAL B | contract-API |
| S16 | `two_balls_that_touch…`: a fragile two-part layer | no | yes | UNILATERAL B | test-gap |
| S17 | `a_band_that_folds_on_the_way…`: a fabricated sweep | no | yes | UNILATERAL B | test-gap |
| S18 | `a_distance_bows…` reads one nappe only | no | yes | UNILATERAL B | test-gap |
| S19 | `ends` names two things | no | yes | UNILATERAL B | code |
| S20 | The refusal does not say the far-parts check caused it (B's scope section) | no | yes | UNILATERAL B | contract-API |

None enters the tally: none is a MAJOR. A's style 1 (the "near its stop" list) is finding 1 again and is not counted here.

## Where the dedupe was unsure
- **Row 2** is one row because both reports raise it as one finding, and the overlap is its core. Split by missing test, it would be one bilateral row, one unilateral to A (MINOR: `room`, `clear`, first layer) and one to B (harmless): 12 findings, 5 bilateral, 3 to A, 4 to B. Tally unchanged.
- **Rows 1 and 4** share a cause (`room` cutting near a fold). Kept apart: one is a changed answer, the other time. Merged, the row would be bilateral, but B denies the refusal.
- **Rows 3 and 7** touch one condition in `grown_ball`, with different defects: the missing chord test, and the comparison at equality. **S15** is close to row 7, and was kept as the doc and API side of it.
- **S8 and S10** are about one README sentence, with different objections. **S17** and A's remark in finding 2 (the cell folds all over) are about one test, with different objections.

## Counts
- Distinct labelled findings: 10. Bilateral 5 (rows 2, 4, 5, 9, 10); severity diverges on row 4, and on 9 and 10 A gave no label.
- Unilateral to A: 2 (1 MINOR, 1 NOTE). Unilateral to B: 3 (2 MINOR, 1 NOTE). MAJOR in either report: 0.
- Style points: 20. Bilateral 5, unilateral to A 3, to B 12.
- **Tally candidates: 0.**

## Contradictions of fact
1. **Is anything that built now refused?** A: "`fillet_edges` at 13.8 mm builds with the new call skipped (7 faces). At this head it refuses `Ungrown/Undecided`". B: "no fillet that built before and is refused now"; "Shapes given up on: none found" (62 edges, on and off). A's is an executed counterexample; B's is a none-found over other poses. B's list names no pipe-and-rod pose near its fold.
2. **Do cones from outside reach the cap?** A: two 45° cone cases, ball outside, are refused "at 97 % of the largest and up". B, of cones from outside: "I found no case that crosses it: where I pushed further, the growth itself was undecided first". The poses may differ.
3. **Can another answer change?** A: "asked last, so no other answer changes" misses a case, `ContactsMeet` becoming `Undecided`. B: "`Undecided` comes after the last layer and the readings, so no stop changes". The code tests the fold only, and `judged` reads the chord later, so A's path exists. If B means `Stops` alone, both are true.
4. **Does the right-angle rule hold at a seam?** A: "It holds through either join, so pieces that meet at both ends are fine". B: `joined` "takes two stretches at a seam for one run when they are not", so the code may be right "but not by the argument it gives".
5. **Can a carve skip the check?** A: "no carve on main skips the check"; a growth that folds is handed on unread "but `judged` refuses it". B: "A fold reading whose low end equals `escalate` to the bit is carved unread".
6. **Hosted jobs (trivial).** A: all skipped but `gate ok`, `merge ref` and `change filter`. B: "every job skipped", with `gate ok` a success. Both conclude that no test ran.
