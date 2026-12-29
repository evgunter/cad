You review PR 12174 of evgunter/cad (branch shell/axial-corner-pairs): "An axial corner keeps the sense its curves cross in, so arcs that meet at an angle shell". One full review: claims to falsify, and style.

FROZEN HEAD: 3fcf8562bd38cc574f4d972ad508c4f822c9fe97. Merge base with main: 1e0d0553fc1d8a52a7e77a35f2d13fd397f21d49. If the branch moves, stay on this head.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md, docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), crates/geom-brep/README.md on O4 and C7, the PR's body, comments and threads, and the tracker rows that the diff touches. PR 12076's review (REPORT.md on shell/review-12076) is of the code that this replaces, and you may read it: it is the one exception to ISOLATION below.

BACKGROUND. A shell or an offset of a turned body finds each corner of the outline again in the half plane through the axis (crates/topo/src/offset_axial.rs). main has one way for a line and a circle, one for two lines, one for a smooth joint, and none for two circles that cross at an angle. The PR has one rule for all: a corner keeps the sense in which its two curves cross (`meet`, `Crossing`), with the common part of the two moves carried in closed form (`alike`) and the rest answered by a slide (`slid`).

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. The sense is the whole choice between the two crossings. Attack it where the curves part and meet again on the way from the old place to the new, where a moved radius passes zero, where one circle comes to lie inside the other, where the old corner stands on or near the line of centres, and with moves of opposite sign or one of them zero.
2. No wrong body, at any ε: a corner that is on both moved surfaces, but is not the one that the offset keeps, is the failure to look for, since a check that each corner lies on its surfaces passes it. Reference volumes must not come from this code.
3. The split of the move into a common part and the rest is a choice of arithmetic and gives the same crossing whatever is picked (`picks`, three times). Measure the rounding at both picks near their switch, at 1.37e-12 too, and with a radius of 1e-4 beside one of 1e3.
4. Nothing that main builds refuses now. The author found three at 1.37e-12. Look for more there, and for any at the default ε, with a family of your own. Say whether "a matter of rounding on either tree" is true of the three.
5. `Meeting::Carried`, `Unplaced` and `Tied` divide what is left rightly: is there a pair that refuses as one and is truly another, or a tie that has an answer? Is the order of the readings (near, then the arms, then the side) needed, and is a reading in band ever swallowed (`apart` is read early and used late)?
6. `solve_pairs` takes the first pair that crosses, at a corner of three or more profiles. Is the answer the same whichever pair is walked first? If the pairs disagree, what comes out?
7. The azimuth and the two caps (`cap_pair_corner`) go through the same rule: right by a computation of your own, wedges of more than a half turn included.
8. Bodies read back from STEP, transformed and mirrored bodies: the same answers as native ones.
9. The refusals that are left say what is true, and their way out works.
10. The rows go red when the code is wrong. Mutate: the sense's sign, the slide's divisor, `alike` left out, the band readings, the tie. Which mutants live?
11. The rows closed are really answered, and docs/predicate-dimension-audit.md says what the code does. The three bodies that cross themselves at a 120 mm wall are main's gap (`the-f64-cavity-gate-refuses-thirty-two-valid-shells`) and not a wrong corner: check one.
12. Structure. Is `Crossing` the simplest form of this rule? Is `sweep::test_support::turned_outline` a reference that is independent of the code under test?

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
