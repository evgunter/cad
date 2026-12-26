You review a pull request in evgunter/cad, a B-rep CAD kernel in Rust. You are its only reviewer. Write no fix to the unit's branch, and post nothing on GitHub.

THE UNIT. PR 11692, "The offset doors refuse a moved spline edge that crosses itself, and name the wall". Branch shell/edge-against-itself, frozen head 24f92d80b4ea289efbe0ccbdf6a34eb38dab2997. Review exactly that head: `git fetch origin shell/edge-against-itself`, then check out the commit. Read the PR body, its comments, the diff (against its merge base with main, 122462aba6b399ff7d063ae9a6349144dd42f440), and as much of the surrounding files as you need. Letter M, a single full review: claims and style. crates/topo/src/loop_crossing.rs (`edge_reads`, `Read::meeting`, `Read::joined_at`, `edge_meets_itself`) and crates/topo/src/edges_apart.rs are its heart.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md (the second half of this brief), docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), the parts of crates/geom-brep/README.md on O4 and on C1 to C3, and the tracker rows that the diff touches.

BACKGROUND. A shell or an offset moves walls inward, and each edge between two walls is found again. A spline edge that narrows to a neck can come out crossing itself. Main's shells caught that only at the last check of the finished body, with no word of the wall, and the single-face offset doors handed the body out. The PR has every offset door ask, before it builds, the same reading that the last check ("tier 3") makes.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. No offset door hands out a body with a flat face whose moved spline edge crosses itself. Attack with outlines of your own: necks, bulbs, S-bends, closed splines with one vertex, rational splines, an edge that crosses itself by a hair, or whose ends come near its middle; walls moved in, out, alone and together; at 1e-3, 1e-6 and 1e-9.
2. Nothing sound that main serves is lost. The PR says that it is no stricter than tier 3 but for a decided touch. Survey: every moved body that main serves and head refuses, with a reference of your own for whether its edge crosses itself. Try tight turns, high degrees, many knots, long thin lenses that stay simple, and a big and a tiny scale. Is "undecided" ever the answer to an edge that is plainly simple?
3. What the PR leaves unread is safely unread: edges of curved faces, and an edge with the face on both sides. Can a door still hand out a wrong body there, and does the PR, or a tracker row, say so?
4. The wall that the refusal names is the right one, at all four doors, with several spline edges and with a wall made of several faces; and its way out is real: a thinner wall does open the body.
5. Both new refusals keep their meaning through the shell, the editor's sentences and Python. No other refusal changed its kind or its words. Look for one that used to be a named escalation and is not now, and for a scalar other than f64.
6. Tier 3 answers exactly as before on every edge. The PR takes shared functions out of its reading. Compare verdicts on main and head over a survey of edges.
7. The draft's `unreachable!` cannot be reached by any body or pull direction.
8. **Bodies read back from STEP.** Take each kind of body that you try natively, write it to STEP, read it back, move it, and compare.
9. The rows go red when the code is wrong. Mutate the reading, the cut that is left out between two joined parts, and the face that is named, on this head.
10. The cost. Time the shell and the single-face offset of a plain box, a rounded box, and a prism with a spline of 20 and of 200 control points in release, on main and head.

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
