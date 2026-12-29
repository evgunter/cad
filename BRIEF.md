You review PR 12076 of evgunter/cad (branch shell/smooth-joint-corner): "A turned body whose arcs run smoothly into their neighbours shells true". One full review: claims to falsify, and style.

FROZEN HEAD: 6f81ce54d8424acb8118f9881ab409241b4c2851. Merge base with main: b472db9be356f362df4eb9da157f6ff96af61ee2. If the branch moves, stay on this head.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md, docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), crates/geom-brep/README.md on O4 and C7, the PR's body, comments and threads, and the tracker rows that the diff touches.

BACKGROUND. A shell or an offset of a turned body finds each corner of the outline again in the half plane through the axis (crates/topo/src/offset_axial.rs). Where an arc runs smoothly into its neighbour, main decides on the sine at which the moved line and circle cross. That is the root of a rounding there, so main refuses or builds by chance, and two circles it never solves. The PR carries the old corner by the two moves, and decides on a length: how far the old corner's image under one move stands from the other moved surface.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. No wrong body. The author says that every corner is checked on every surface that meets there, so the difference between smooth as stated and smooth by chance can only give refusals. Attack that: arcs just off tangent on both sides, creases of 1e-13 to 1e-2, joints where the moved arcs cross twice, or where the wall nearly uses an arc up, a tiny radius beside a huge one, S-curves, arcs tangent on the inside, a corner where a third face meets, a joint on the axis.
2. A corner carried is the right corner: within ε of the true crossing or touch of the two moved surfaces, at every ε, in every mix of moves: both by the same amount, by different ones, one not at all, inward and outward. The single-face offset and the draft reach the solver too, where the moves differ, so that a smooth joint parts or turns into a crossing.
3. Nothing that main builds refuses now, and no volume of it moved by more than ε over the surface. The PR's counts were taken before its last two merges of main: take your own on this head, with a family of your own and not the author's.
4. The one choice between "read the edge" (two circles) and "read the gap" (a line and a circle) is sound. Is there a pair for which the two answer differently, and what comes out? Should there be one rule?
5. The azimuth arm, which no drawn profile reaches: is it right by a computation of your own, and is it true that nothing reaches it, a body read back from STEP or a transformed one included?
6. The refusals that are left say what is true, and their way out works.
7. What the merge with PR 10868 did in offset_axial.rs keeps that PR's own rows and its meaning.
8. **Bodies read back from STEP.** Take each kind of body that you try natively, write it to STEP, read it back, shell it, and compare.
9. The rows go red when the code is wrong. Mutate: the side of the root, the length's threshold, the image under the wrong move, the pair of two circles. The two wedges and the tour's bulb: do their volume checks have the power they claim?
10. The rows closed are really answered, the one narrowed is narrowed rightly, and docs/predicate-dimension-audit.md says what the code does.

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
