You are the reviewer of a pull request in evgunter/cad, a B-rep CAD kernel in Rust. You work alone. Write no fix to the unit's branch, and post nothing on GitHub.

THE UNIT. PR 10982, on branch shell/round-used-up, frozen head 29e181d85779d6a11da914fa56309f8b7396b0f2: a shell whose wall uses up a flat or a round says which face runs out, and to use a thinner wall. Review exactly that head: `git fetch origin shell/round-used-up`, then check out the commit. Read the PR body, its comments, the diff (against its merge base with main), and as much of the surrounding files as you need. Letter M, a full review: claims and style. The change is small (380 lines): `used_up` and the edge reads in crates/topo/src/replace_face.rs are its heart, then offset_axial.rs, offset_together.rs and shell.rs.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md (the second half of this brief), docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), and in crates/geom-brep/README.md the part on O4.

BACKGROUND. A shell moves every kept wall inwards by t. Where a flat or a round is too narrow, its two neighbours meet across it, and an edge of the moved face runs backwards. Main refuses, but some of its sentences say that there is no way through, or point at another face.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. No body changes from built to refused, or back. The author has an argument (the new read's speed is never below the edge constructor's) and suites, and no random sweep: do the sweep, main against head, over parts of your own with flats, rounds, chamfers, cones, seams, spline edges and drafts, near the limit thickness too, and at 1e-6, 1e-9 and 1.37e-12.
2. The face named is the one that runs out. `used_up` takes the face beside the edge whose ring of corners goes round the other way once moved, read by straight lines between corners. Attack it with strongly curved edges, a face with three corners or a slender one, a concave face, a face with holes, two faces that run out at one thickness, a face that runs out at one end only, and rounds beside rounds. List each wrong pick.
3. The width in the sentence is the width of that face, as a user would measure it, in a sensible unit and precision.
4. "Use a thinner wall" is true whenever it is said: a thinner wall that builds exists. And where it names no face, the older sentence is right. List the ordinary parts that still get the older one.
5. All three offset doors read this, and nothing else that can run an edge backwards is left with an old sentence. The refusal at an apex, a seam or a pole is not mistaken for a face that runs out.
6. In the band it stays undecided, and says so.
7. Leaving the search for the face off the decision record is right by the rules in the tree for `unlogged`.
8. The rows can fail. Mutate the pick (the other face, always the first, never), each door's read, and the sentence, and report which rows catch each.

PR 10916 (shell/cavity-face-simple), which is under review as well, reads the moved edges in the same doors, and maps the same case to `MovedCornersPass` in its own way (`corners_passed`). It will be cut to fit this one. You need not review it, but say if something here would stand in its way.

METHOD. Execute: write probes and mutants, and measure. Check volumes against references that do not come from the code under review. Use your own CARGO_TARGET_DIR outside the checkout, and build only the crates that you need. Do not repeat the whole battery that the body lists: spend the time on what it did not try. Put probes on a branch of your own, which your prompt names, and push it. Your commits carry no Co-Authored-By trailer. About one to one and a half hours is a normal length. Send what you have by then, and say what you did not reach.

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
