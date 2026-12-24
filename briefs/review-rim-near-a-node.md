(ONEROUND orchestrator) You are the REVIEWER of the unit `main-red-a-rim-near-a-node-answers-differently-by-operand-order-since-pr-9446` in `evgunter/cad`: two equal rods that cross, one of them ending close to the point where their walls touch (the *node*), built or refused differently by the order of the operands. A FULL review. Review the FROZEN head `fb049978c58232927c4df8338d15f3016d12a2ea` (on `oneround/rim-near-a-node`) and nothing later. If `git rev-parse HEAD` says otherwise, check that sha out and say so. **Diff against `458085c7a75943dba258f8c3dab2592f5be7a23c`**, the main that it holds.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The two items it closes, `work/oneround/main-red-a-rim-near-a-node-answers-differently-by-operand-order-since-pr-9446.md` and `work/oneround/a-cap-ten-zeros-off-a-node-aborts-at-the-join.md`, and each other row that the diff touches under `work/`.
- The draft of the PR's body, `analysis/oneround/rim-near-a-node/BODY.md` at commit `cc78b4e34d` (branch `oneround/rim-near-a-node-body`). What it says is claimed, not shown.
- `docs/DESIGN.md`: `[tolerance.recourse]`, `[loud-failure]` and what it says of an answer within the band. `crates/topo/README.md` on the gates that an operator passes and on what tier 3 reads at rest.
- `Body::certify_rebased_run`, `past_the_endpoint_pins` and `is_endpoint_residual` (`crates/topo/src/euler.rs`) with every operator that re-bases a run; `carried_chord_refusal` and `SegmentCurve::refusal` (`crates/topo/src/chord_join.rs`) and what the split verb and the Boolean do with each refusal.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **CARRYING AN EDGE LETS NO WRONG BODY OUT.** The gate that re-certifies an edge whose end an operator moves now carries the edge, and does not refuse, where the same check fails in the same way at the ends that the edge had before. The ground is that the move made nothing false, and that every edge is read at rest by tier 3. Find a finished body, or one that any public door hands on, that holds an edge the old gate refused and that nothing reads later. Look at each caller: the Boolean's zip, merge and finish, the split, `set_edge_curve`, the blends, the healing doors, and a body that never meets tier 3. One is a MAJOR.

C2. **"FAILS THE SAME WAY" IS THE RIGHT QUESTION.** The two refusals are compared as values. Can they be equal and yet the move have made something worse, for a check that reads an end after all? Can they differ in a digit and so refuse an edge that the move did not touch, and does that follow the operand order again?

C3. **`past_the_endpoint_pins` SAYS WHAT THE CERTIFICATION DOES.** For each variant and each check, confirm in the certification's own code that it is raised only after both endpoint pins passed where the function says `true`. One said `true` that can be raised before the pins hides a moved end. The match is exhaustive over names, and nothing ties it to the order of the code: is there a row that goes red when that order changes?

C4. **THE REFUSALS SAY WHAT IS TRUE, AND WHAT TO DO.** An in-band reading at a carried chord's mint now stands by its margin (`SectionArcEscalated`, `Escalated`), where it was a kernel fault or a "tangent" limit. For each: is the thing named the thing that was read, and does the recourse it prints help the user who follows it? The lane leaves one question open, on the cone's row (`work/sectcone/a-crossing-near-a-cone-faces-rim-refuses-at-the-minted-edges-description.md`): there the miss of 1.09e-9 may come from the kernel's own computed points and not from the input. If it does, a refusal that asks the user to move the parts or tighten the tolerance is the wrong one. Settle it by measuring, with more digits or at other ε.

C5. **THE ROW ASKS FOR LESS AT THREE EXACT EDGES, AND ONLY THERE** (`bisector_nodes.rs`: the offsets where a distance is ε, Kε or √(2Kε)). At those each of the six cells builds rightly or refuses typed, and at 0.99 and 1.01 of each, and everywhere else, the six agree. Since the merge of main the row also takes a thin sliver's refusal as `InBand`, which carries no margin, where it took `Margin`: is that the same refusal, said less well, or another one? Is the reason given for the edge true: that the two orders decide two different true distances there, one on each side? Is anything else loosened: a pose dropped, a volume not checked, a refusal accepted that says too little?

C6. **WHAT MOVES.** Over 960 poses the lane counts fewer kernel faults than main (42 to 24, 42 to 24 and 36 to 24 at the three ε), none that is new, nothing that built and now refuses, and no wrong body. The 24 left are filed. Look for a body that moves the other way: rods, cones and blocks meeting near a node, a seam or a rim, in both orders, joined, cut and intersected, turned and mirrored, at 1e-6, 1e-9 and 1e-12. Check volumes against a closed form or against the other order.

C7. **WHAT WENT AWAY** (`TangentArc::Moved`, `rebased_arc_tangent` and the two conversions that read it). No refusal that a caller, the GUI, the Python binding or a test matched on is now unreachable or renamed without a word.

C8. **THE TESTS.** For each row added or changed: can it go red, and is it red for the defect that it names? Plant at least four mutants of your own: the gate that carries everything, the gate that carries nothing, one check moved across the pins in `past_the_endpoint_pins`, and one arm of `carried_chord_refusal` dropped. The lane says that three mutants of the gate turn no row red: every check before the pins listed as after them; only the wedge excused, and no later check; and a later check's refusal excused without asking at the present ends. For each, say whether a body can reach the difference. Where one can, that a wrong answer goes unseen is a finding, and the row that would see it is worth writing.

C9. **THE SENTENCES NOBODY CHANGED.** Sweep for prose, on the tracker too, that still says that every refusal of the gate but an endpoint's is unconditional, or that a move can make an arc tangent, or that PR 9446 is the cause.

METHOD.
- Use your own target dir outside the worktree, and confirm a `Compiling <crate>` line before trusting a run. For base against head use a second worktree of `458085c7a75943dba258f8c3dab2592f5be7a23c` with its OWN target dir.
- One build at a time. Launch anything that can outlive 600 s detached (`setsid`) and poll it in the foreground. Never end your turn with work running.
- Run topo's fast set at the default ε, and the unit's rows at 1e-6, 1e-9 and 1e-12. Whether you run more is yours to judge. The lane ran a selection of 1,248 slow rows by the names it touches, before it merged main, and no other slow row. Never build with `--all-features` for a slow run.
- Build bodies, plant mutants and run things. Mark a claim you only read as read. Rows worth keeping go in your report as code the fix pass can lift.
- GitHub is `gh api` REST only (no `gh pr`, no GraphQL). Do not read any branch under `analysis/`. Do not push to the unit's branches, and dispatch nothing.

THE REPORT. Write `review/rim-near-a-node/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-rim-near-a-node-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it ONCE, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (a red probe, a mutant, a red CI row, a measured wrong value: give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Deviations: reported in the items, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected.
- What you executed, with counts, and what you only read.

Then send me (the session that created yours) at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts. Then stop and wait; a read of the fix pass may follow.
