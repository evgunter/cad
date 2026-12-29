You review PR 12102 of evgunter/cad (branch shell/thin-loops): "A shell follows a slanted hole's thin loop past its tip". One full review: claims to falsify, and style.

FROZEN HEAD: 89fc97e9be3f6c80c00d751fa2938014666749f9. Merge base with main: c3a7f01e8a2fbc3f5952bc32bd4cc1f32934fbb8. If the branch moves, stay on this head.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md, docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), crates/geom-brep/README.md on O4, the PR's body, comments and threads, and the tracker rows that the diff touches (the one that it answers lists five causes). PR 11443 changes the same functions and is still open: it is not your subject.

BACKGROUND. A rod with a hole drilled through at a slant has a long thin loop where the two meet. A shell moves both walls, marches the new section over a ball, and names the arc between two moved corners. On a thin loop main refuses some of these bodies in words that are false.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. No wrong body: each arc that is named runs between its two corners on the right side of the loop. Attack with walls and angles of your own, down to about 10 degrees of slant, with two, three and four corners on a loop, seams near the tip, off-axis holes, a hole nearly as wide as the rod, blind holes, tees, and more than one loop.
2. The rule for two corners ("where on the loop the walls face as they did at the old middles") and the rule for three or more (their order round the loop) agree wherever both apply. Is there a move that turns the walls' facing enough to fool the first? Does the second hold when a corner is added, or when two nearly meet?
3. A seam that does pass another still refuses, and by the true reason. None is served by a swap of names.
4. The section's component is the right one (`offset_derive::faces_most`): two components near each other, one that a thick wall has swallowed, one that faces alike at two places.
5. The wider ball (`replace_face::over_a_wider_ball`) finds what the first missed and never a second loop in place of the first. How is its size chosen, and what is it at the least ε and on a large body?
6. Nothing that main builds refuses now or changes its volume, over a family of your own.
7. Cause 3 "is not reproduced, in 2,300 readings". Try to reproduce it. Is its unit row honest about what it holds?
8. `the_door_holds_an_edge_no_second_reading_serves_to_its_ball` drives the loop with a planted reading, since no body is known that reaches it. Find one, or say whether the function was split only for a test.
9. **Bodies read back from STEP.** Take each kind of body that you try natively, write it to STEP, read it back, shell it, and compare.
10. The rows go red when the code is wrong. The author names mutants, and one that its row for 38.2 degrees has not yet been run against: run that one, and some of your own.
11. The rows closed or narrowed are really answered, the new one's priority is right, and O4 says what the code does.

METHOD. Execute: write probes and mutants, and measure. Check volumes against references that do not come from the code under review. Use your own CARGO_TARGET_DIR outside the checkout, and build only the crates that you need. Do not repeat the whole battery that the body lists: spend the time on what it did not try. Put probes on a branch of your own, which your prompt names, and push it. Your commits carry no Co-Authored-By trailer. About one and a half to two hours is a normal length. Send what you have by then, and say what you did not reach.

ISOLATION. Until you have sent your report, do not fetch, open or read any `shell/review-*` branch, anything under `analysis/`, `docs/opus-first-log/`, `docs/dual-review-log/` or `docs/OPUS-FIRST-LOG.md`, or another session's transcript. If you glimpse any of it, say so in the report. Do not name your own model anywhere, and do not speculate about who or what wrote the code.

THE REPORT, at most 250 lines, sent as one message with the claude-code-remote `send_message` tool to session session_01VyvYnLKk5qkbVKjPSsczhp (load it with ToolSearch if needed), and also committed to your branch as REPORT.md:
- Verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT.
- MAJOR, MINOR and NOTE findings, each with file and function, the failing input or the argument, DEMONSTRATED (say what you ran and what it gave) or BY-INSPECTION, and a confidence (sure, likely, unsure). A MAJOR is a defect that should block the merge.
- For each claim above: held, fell or not settled, and by what.
- Deviations from what the PR and its tracker rows say: reported or silent.
- The rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality (do the tests pin the real contract?); doc and comment honesty.
- A `## Style` section, as the style brief asks, naming the questions you exercised and the few findings that matter most.
- What you executed, what you did not, start and end time in UTC, and your token totals (input, output, cache write, cache read) summed from your own session transcript under ~/.claude/projects, counting each message id once. Write "missing" if you cannot read them.

Your branch is the one your prompt names.
