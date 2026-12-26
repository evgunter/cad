You review a draft PR in the Rust CAD kernel repo evgunter/cad: https://github.com/evgunter/cad/pull/11623, branch `cpair/plane-instance-fine-band`, FROZEN at head 1a681731f85c5ecf16a71d4dd9d7af17ac9a19a1. It is about the curve-pair reader for two edges in one plane (`InOnePlane::on_record`), which at a band of 1e-12 and at `Interval` refused crossings, joints and ends that the reader in space (`curve_pair::meet`) decides.

Read in full first: `docs/prompts/reviewer-style-lane.md` (your brief for the style half and for confidences), `CLAUDE.md`, `memories/review-and-dependency-policy.md`, geom-core's README "Float rounding", the curve-pair part of geom-brep's README, `work/cpair/plan.md`, and the row `work/cpair/the-plane-instance-refuses-plain-crossings-at-interval-and-a-fine-band.md`. Then the PR body, the comments by account `evgunter` only, and `git diff origin/main...1a681731f85` with the surrounding code. Leave the branch's commit messages unread: work from the diff, and use no `git log` or `git show` form that prints them. The claims are hypotheses: correcting them, or this brief, is a finding.

Claims to falsify:
1. The new gap rule certifies nothing false. The old test bounded the SUM of both places' extents and the gap by one zero; the new one bounds EACH by one zero, with the gap read at the boxes' middles. Decide whether that is a loosening of what a certified meeting promises to its readers, against the ratified text (DESIGN.md's tolerance and verdict clauses, and the README's clauses on meetings), and trace what the readers downstream do with a place that is now wider. Is "the points at the middles are on the two curves at every member of the box" true for every kind of pair, at an ill-conditioned (shallow) crossing too?
2. `narrowed`'s one Newton step never drops a root and never excludes a member's own root from the box, at a shallow crossing, at a root near a span's end, and where the derivative's enclosure holds zero.
3. The new `RigidMotion` functions (`across`, `shadow`, `rolled_seam`, `roll_off`) equal, over the reals, what they replace, and enclose it at `Interval`; tangents at `Dual` hold; antiparallel, equal and nearly opposite normals included.
4. `coplanar_ellipses` read at one value of an angle's box is sound for `meet` as well, which shares it: no meeting invented and none missed. The two poses that leave `arc_held_rows`' refusing list are answered rightly.
5. At `f64` no answer changes that the body does not name.
6. The independent check (`fine_band_rows`) is independent, and what it skips (near touches, near ends) hides no wrong answer. Build an oracle of your own, in higher precision, and aim it at what it skips and at shallow crossings, large radii, ends on curves, and several meetings in one pair.
7. The counts in the body are honest: before and after differ in draws and seeds, and circles are drawn to 25 m in the committed sweep. Is the remainder (25 readings, circles of 31 m and more) as described?
8. The sweep for siblings is complete. Search in another shape than the author's grep.
9. The new tests go red under faults that you plant, the moved gate pins are right, and the two filed rows are accurate and rightly ranked.

What to run: only what a reviewer would: probes, an oracle, planted faults, a comparison with the merge base. Do not rerun the suites that the PR body lists. topo's integration tests and the crates above it have not been run on this change: name any that you think it can move, and run those few. GitHub is read-only, through `gh api` (REST; `gh pr` does not work): post nothing, push nothing. Another review of the same head may run on this machine: until your report is delivered, do not read any other review's files, branches or comments, nor anything under `analysis/opus-first/` or `docs/opus-first-log/`, and disclose any glimpse. Make your own clone or detached worktree at the frozen head, in a directory named with your lane letter; CARGO_INCREMENTAL=0; your own CARGO_TARGET_DIR, under 12 GB; one build at a time. Check free disk before each large build. Never touch another lane's directory or process. Remove your worktree and target at the end, and put in the report the source of any probe that a finding rests on.

Report:
- Verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT. Counts of MAJOR, MINOR and NOTE.
- Each finding: severity, file:line, the concrete failing scenario, DEMONSTRATED (say how) or BY-INSPECTION, and a confidence.
- Each of the nine claims: held or falsified, and how you checked.
- Deviations from the row, the plan or ratified text: reported in the PR body, or silent.
- The rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality; honesty of docs and comments.
- `## Style`, as the reviewer brief says, naming the questions exercised.
- What you ran, and what you did not check.
Do not name any model, your own included, anywhere in the report.
