You are the reviewer of a pull request in evgunter/cad, a B-rep CAD kernel in Rust. You work alone. Write no fix to the unit's branch, and post nothing on GitHub.

THE UNIT. PR 10954, on branch shell/torus-declared-seam, frozen head 52385eb026181e098a43f8c8cf400ec6ed99f730: a ring united with a rod, a ball, a frustum or a second ring now shells, because the sketch record that a torus wall's seam circles hold is drawn again on the moved wall. Review exactly that head: `git fetch origin shell/torus-declared-seam`, then check out the commit. Read the PR body, its comments, the diff (against its merge base with main), and as much of the surrounding files as you need. Letter M, a full review: claims and style. Much of the diff is a move from offset_axial.rs and replace_face.rs into crates/topo/src/offset_restate.rs. Find what is not a move, and read that hardest.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md (the second half of this brief), docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), in crates/geom-brep/README.md the part on O4, and in docs/PCURVE-UNIFY-DESIGN.md the parts U2 and Q3.

BACKGROUND. An edge made from a sketch keeps a record of the sketch entity that it came from (a point that was turned, a segment, an arc), as an exact description. An offset has to carry the record to the moved wall or refuse. A wrong record changes no volume and no mesh, and shows only later, where something reads it.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. Each record on a moved body says the truth about its edge: the place, the sense, the parameter range, the sketch plane, the angle, and the kind. Read it with a measure of your own, all along the edge and off it, and through whatever reads records later (step export, transforms, a second offset or shell, booleans, naming, a save and a load). Try rings and elbows turned, moved, mirrored and scaled, partial turns, negative angles, a ring made by a sweep, a ring whose tube is moved outwards.
2. The shelled bodies are right: volumes against numbers that do not come from the kernel, closed and opened, thin and thick, with the rod off centre, tilted and off the ring's middle plane.
3. The move into one home changed no behaviour that is not named: main against head over the axial door's bodies, the per-chart door's and the general door's, their refusals and sentences included. Nothing that built refuses, and nothing that refused is served wrongly.
4. The refusals that are kept (an arc or ellipse whose edge's ends move; a segment or a strut under an offset that is no rigid shift) are truly reached by no ordinary body. The author listed the records of 27 bodies. Look for a body that is not among them.
5. A segment whose moved ends stand off its sketch plane now refuses, and is not flattened. In the band it is undecided. No ordinary body is lost by it.
6. "One is left as it was: the fitted wall's arm refuses a declared record", and no door drops a record in silence. The author's search could not see that. Look.
7. The one home has one rule, and the three doors differ only in what they hand it. No second copy is left, and no door's special case is hidden in it.
8. The rows can fail. Mutate: the record's phase, its sense, the point's radius, its height, the sketch plane, a record left at the old wall, the plane check off, the wrong branch where a moved circle meets the sketch twice. Report which rows catch each, fast set and slow set apart.
9. The rows' tolerances are no wider than what they measure owes. One was widened by the width of the volume reading itself.
10. The README's text says what is true now.

At the frozen head some things were not run by the author: the new rows at the least tolerance (1.37e-12) after main was merged, editor-core, and the demos. Run what you think is likely to find something.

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
