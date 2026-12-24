You are the reviewer of a pull request in evgunter/cad, a B-rep CAD kernel in Rust. Write no fix to the unit's branch, and post nothing on GitHub.

THE UNIT. PR 10439, "shell: an opened face takes no room, so a tray opens for any floor thinner than it is deep". Branch shell/held-face, frozen head 42ae4ebb16047e2ce64b31ef53c3adc75f02bce1. Review exactly that head: `git fetch origin shell/held-face`, then check out the commit. Read the PR body, its comments, the diff (against its merge base with main), and as much of the surrounding files as you need. Letter M, single review, full: claims and style.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md (the second half of this brief), docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), and the offset section (O1 to O5) of crates/geom-brep/README.md.

BACKGROUND. `shell_open` makes the closed cavity first (every face moved inward), then joins it to the outside at the faces that are opened. An opened face used to go in by the whole thickness t and be moved back out, so a tray refused as soon as its floor was half as thick as the tray is deep. Now an opened face goes in only as far as `opening_depths` says, often not at all. The square ends of the walls (O4) are a later PR, and what refuses for want of them is intended.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. The result never depends on how far an opened face goes in. The body says that it is a free choice. Force other depths (0, the author's, t, and one in between) on the same inputs: every pair that builds gives the same body. If any two differ, that is a wrong body.
2. `opening_depths` reads each boundary edge at its two ends and its middle. Find a boundary whose deepest place lies elsewhere: a slanted mouth on a cylinder or a cone, a long arc, an ellipse, a closed edge (whose two ends are one point), a concave outline, a boundary with a hole. What happens when the depth is too small: a refusal, or a wrong body?
3. `wall_clearance` with d_a + d_b in place of 2t is still a true bound, tilted pairs in its drift window included. Two KEPT faces that would cross always refuse here or in a later gate. Look at a tilted opened face, a floor in steps, an opened face with an island or a boss that stands under it, a kept face that faces another through the opening, and voids.
4. Thickness near, at and past the depth of the tray: 3 mm less 1e-6, 1e-8, 1e-9 and 1e-10 m, and just past it. Right body, or a refusal whose sentence is true and says what to do.
5. An opened spline face "stays put". Is that right for a dome of a spline above upright walls and above leaning ones, and does one that used to refuse now build wrongly?
6. In-band distances go in by t. Is every branch of `chart_moves` answered safely, at Interval and at the tolerances 1e-6 and 1e-12 too?
7. Several openings: opposite, adjacent, on different solids of one body, on a void's face, and all but one face opened. Every opening that built before this PR still builds, with the same body. Compare with main on a sample of your own.
8. The three rows that changed did not guard an answer that now goes unguarded. Mutate `opening_depths` (always 0, always t, minimum in place of maximum, only the ends) and the clearance bound (d_a only, 0), and report which rows go red.

METHOD. Execute: write probes and mutants, and measure. Check volumes against references that do not come from the code under review. Use your own CARGO_TARGET_DIR outside the checkout, and build only the crates that you need. Do not repeat the whole battery that the body lists: spend the time on what it did not try. Put probes on a branch of your own, which your prompt names, and push it. Your commits carry no Co-Authored-By trailer. About an hour and a half is a normal length. Send what you have by then, and say what you did not reach.

BLINDING. Do not name your own model anywhere, and do not speculate about who or what wrote the code.

THE REPORT, at most 250 lines, sent as one message with the claude-code-remote `send_message` tool to session session_01VyvYnLKk5qkbVKjPSsczhp (load it with ToolSearch if needed), and also committed to your branch as REPORT.md:
- Verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT.
- MAJOR, MINOR and NOTE findings, each with file and function, the failing input or the argument, DEMONSTRATED (say what you ran and what it gave) or BY-INSPECTION, and a confidence (sure, likely, unsure). A MAJOR is a defect that should block the merge.
- For each claim above: held, fell or not settled, and by what.
- Deviations from what the PR and its tracker rows say: reported or silent.
- The rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality (do the tests pin the real contract?); doc and comment honesty.
- A `## Style` section, as the style brief asks, naming the questions you exercised and the few findings that matter most.
- What you executed, what you did not, start and end time in UTC, and your token totals (input, output, cache write, cache read) summed from your own session transcript under ~/.claude/projects, counting each message id once. Write "missing" if you cannot read them.

Your branch is the one your prompt names.
