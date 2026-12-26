You review a draft PR in the Rust CAD kernel repo evgunter/cad: https://github.com/evgunter/cad/pull/11485, branch `curve/duals`, FROZEN at head 4813f7a0ae87403dafc50527d56a65cc94714e76. Two constructions (`skin_with`, `interior_iso_u`) pick a simpler formula where weights are equal in value, and kept that formula's tangent, which was wrong. The PR adds two doors to `SpanLocate` in geom-core (`read_exactly`, moved from the mate solver, and `moving_as`) and uses them. It is the first of two stacked PRs; the second makes the selection itself read the value alone.

Read in full first: `docs/prompts/reviewer-style-lane.md` (your brief for the style half and for confidences), `CLAUDE.md`, `memories/review-and-dependency-policy.md`, the clauses DL1, DL3, DL5.2 and DL5.3 on geom-core's README and design pages, and the row `work/curve/a-duals-plain-constant-reads-every-slot-and-its-readers-select-by-tangent.md`. Then the PR body, the comments by account `evgunter` only, and `git diff origin/main...4813f7a0ae8` with the surrounding files. The claims below are hypotheses: correcting them, or this brief, is a finding.

Claims to falsify:
1. Values are unchanged bit for bit at every scalar, in `skin_with`, `interior_iso_u` and the mate solver.
2. The derivatives are now right wherever a weight moves: against central differences on inputs that the PR's tests do not use (more sections, higher degrees, uneven knots, several weights moving at once, weights and points moving together, a weight moving out of its case at a boundary row, a net constant along both directions).
3. `moving_as` is right per slot: "moves" is asked of the right quantities (nothing that `exact` ignores and `read` depends on is missing from `by`), a zero tangent, a NaN tangent, a nested dual, `Sym` over a dual, and a dual over `Interval` included. A slot of a K-slot build equals the one-slot build.
4. The tangent taken from the homogeneous formula goes with `exact`'s value consistently: at a dual over `Interval` the pair is still an enclosure of value and derivative, or the docs say that it is not.
5. `SolveScalar::read_exactly` and `holds_a_tangent` are gone with no change of answer in the mate solver.
6. The sweep is complete: no other construction in production code picks a formula by a value test and keeps the wrong tangent, apart from those that the body files or leaves for the second PR. Search with a pattern of another shape.
7. The three filed rows are accurate and rightly ranked, and the tests can go red (plant your own faults, not only the PR's).

What to run: only what a reviewer would. Write probes and plant mutants; do not rerun the suites that the PR body lists. GitHub is read-only, through `gh api` (REST; `gh pr` does not work): post nothing, push nothing. The machine is shared (4 cores, limited disk). Make your own detached worktree under /tmp/claude-0/s/196687540365/scratchpad/ at the frozen head, use CARGO_INCREMENTAL=0 and your own CARGO_TARGET_DIR under /home/user/, stay under 10 GB, run one build at a time, and check `df -h /home/user` before each large one. Never touch another worktree, target directory or process. Remove your worktree and target at the end. Save your probes' source in your report where a finding rests on it.

Report:
- Verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT. Counts of MAJOR, MINOR and NOTE.
- Each finding: severity, file:line, the concrete failing scenario, DEMONSTRATED (say how) or BY-INSPECTION, and a confidence.
- Each of the seven claims: held or falsified, and how you checked.
- Deviations from the row or from ratified text: reported in the PR body, or silent.
- The rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality; honesty of docs and comments.
- `## Style`, as the reviewer brief says, naming the questions exercised.
- What you ran, and what you did not check.
Do not name any model, your own included, anywhere in the report.
