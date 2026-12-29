You are one of two reviewers of a pull request in evgunter/cad, a B-rep CAD kernel in Rust. You work alone. Write no fix to the unit's branch, and post nothing on GitHub.

THE UNIT. PR 12078, "Move a plane's cut through a cone where it is a parabola or a hyperbola". Branch shell/open-conic-offset, frozen head c5dc79e929ae3d7b84df101f14beb3897826d182. Review exactly that head. It is stacked on PR 11443 (shell/seam-slides at 37b33c41a0), which others review and is not your subject. The change alone is `git diff origin/shell/open-conic-offset-base...c5dc79e929`, 22 files; build that base branch for every comparison with the state before. Read the PR body, its comments, the diff, and as much of the surrounding files as you need. Letter H, dual review, full: claims and style.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md (the second half of this brief), docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), in crates/geom-brep/README.md the parts on O4 and on C1 to C7, and the tracker row work/shell/doors-that-read-the-plane-cone-section-do-not-carry-its-open-conic.md with the rows that the diff touches.

BACKGROUND. A plane cuts a cone in a circle or an ellipse, or, where it is as steep as the wall or steeper, in a parabola or a branch of a hyperbola, which do not close. The doors that move a face refused an edge on an open one. Now the edge is picked from the section's components, and its arc is stated again between its moved corners. Two changes reach further than cones: the corner between two planes and a wall in the axial door, and the shell gate that checks that no two moved flat faces cross, which halves every curved edge.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. An edge that moves on a cone takes the branch of the conic, and the arc of it, that it ran on. Attack near the parabola's tilt on both sides, near the axis, where the two nappes' branches are equally near, where a move takes the section from ellipse to parabola to hyperbola or back, across the hyperbola's vertex, and with large moves.
2. A component whose way cannot be read is passed over unless it is the nearest one, and this never picks a wrong branch. The author is least sure of this one, which is pinned on a plane and a cylinder and not on a cone.
3. The arc that is minted again between the corners is the edge, and two edges of one conic that meet at a corner so both end there.
4. `offset_axial::cap_pair_corner` is right for every profile of wall: a line, a circle, and any that reaches it.
5. A corner at a cone's own tip moves on the nappe of its wall, either way up, inward and outward. The author ran inward shells only.
6. The gate that cuts curved edges (`ArcPiece::split`, `walls_cross`) never misses a crossing: a sharper answer, and never a false "clear". It reaches every spline and spiric edge of a shell or a draft. Build walls that do cross, by a little and by a lot, on edges fast and slow, and see that each refuses. Is halving to the zero width right, where it was to the escalation width?
7. That gate's cost, about three times the time for each edge, is fair as a final state, or can be had for less.
8. Nothing that builds on the base refuses now or changes its volume, over a family of your own.
9. No refusal hides its cause, and each is true in its words. Three kinds of body are said still to refuse: is that all, and is each rank in the tracker right?
10. Bodies agree with volumes that the kernel does not produce, on bodies of your own: splits, wedges, chamfered prisms, countersunk holes cut by a flat, cones cut twice.
11. **Bodies read back from STEP** move and shell as the native ones do. Take each kind of body that you try natively, write it to STEP, read it back, move and shell it, and compare.
12. The rows go red when the code is wrong. The author's four mutants are older than claims 5 and 6, and none was run against those two. Run some there.
13. What a reader of `SectionVerdict` is told has changed (`OpenConic` is narrower, `Carry` has the arc's own refusals): does every reader still do right by it?

METHOD. Execute: write probes and mutants, and measure. Check volumes against references that do not come from the code under review. Use your own CARGO_TARGET_DIR outside the checkout, and build only the crates that you need. Do not repeat the whole battery that the body lists: spend the time on what it did not try. The machine has about 16 GB: never build the topo and the sweep test crates in one command. Put probes on a branch of your own, which your prompt names, and push it. Your commits carry no Co-Authored-By trailer. About two to three hours is a normal length. Send what you have by then, and say what you did not reach.

ISOLATION. Another reviewer reads the same head at the same time. Until you have sent your report, do not fetch, open or read any other `shell/review-*` branch, anything under `analysis/`, `docs/opus-first-log/`, `docs/dual-review-log/` or `docs/OPUS-FIRST-LOG.md`, or another session's transcript. If you glimpse any of it, say so in the report. Do not name your own model anywhere, and do not speculate about who or what wrote the code.

THE REPORT, at most 250 lines, sent as one message with the claude-code-remote `send_message` tool to session session_01VyvYnLKk5qkbVKjPSsczhp (load it with ToolSearch if needed), and also committed to your branch as REPORT.md:
- Verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT.
- MAJOR, MINOR and NOTE findings, each with file and function, the failing input or the argument, DEMONSTRATED (say what you ran and what it gave) or BY-INSPECTION, and a confidence (sure, likely, unsure). A MAJOR is a defect that should block the merge.
- For each claim above: held, fell or not settled, and by what.
- Deviations from what the PR and its tracker rows say: reported or silent.
- The rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality (do the tests pin the real contract?); doc and comment honesty.
- A `## Style` section, as the style brief asks, naming the questions you exercised and the few findings that matter most.
- What you executed, what you did not, start and end time in UTC, and your token totals (input, output, cache write, cache read) summed from your own session transcript under ~/.claude/projects, counting each message id once. Write "missing" if you cannot read them.

Your branch is the one your prompt names.
