You review PR 12183 of evgunter/cad (branch shell/inset-with-other-faces): a round wall shells where its inset has other faces than it had. One full review: claims to falsify, and style. Another reviewer has this same brief and works at the same time; neither sees the other's report.

FROZEN HEAD: 6bb4dae90a82fe953dd7ca24f11e53ab89ec3037. Merge base with main: 06d86624fc5aec8e605bad9881d84da9b2f77c72. If the branch moves, stay on this head.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md, docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), the module docs of crates/topo/src/moved_cells.rs, crates/topo/src/cuts.rs and crates/topo/src/shell.rs, crates/editor-core/src/names/README.md (N2, `Keeps`, `Borders`, `Merged`), what crates/geom-brep/README.md says of a shell's cavity, the PR's body, comments and threads, and the tracker rows that the diff touches.

BACKGROUND. A shell moves every wall of a body in by the thickness. A round wall is often drawn in several faces, parted by straight cuts (seams along the rod). PR 11443 takes such cuts off before the move and lays them again after it, since a cut can slide past the edge of a hole. It refused wherever the moved wall did not have the faces that it had before. This PR carries a face that is parted, faces that are joined, and a face that is used up: in the map that says what each new cell is of the old ones (`FaceOrigin`), and in the names that a document keeps (`Inner`, `Keeps`, `Merged`, or none).

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. No wrong body, and no body that main shells is refused or changed. Try bodies that the PR did not: arcs of unlike lengths, holes on several cuts at once, a cut that meets two holes, walls that lean, two round walls in one body, a cut that ends up along a hole's edge, opened ends, a hole drilled from inside, an outward or uneven move where a door allows one.
2. The map is true for every cell. Each face of the result is of exactly the old faces that it covers, and `Face`, `Whole` and `PartOf` each say what their docs promise. In particular: a face whose cut stretches are all swallowed while its area lives on in another face (the author's own least sure point); a part joined to a neighbour that is itself parted; faces that keep a key they no longer earn.
3. A used-up face is really used up, and never a face that was only not recognised.
4. `CutTrouble::WhichFace` is held by no row, since the author found no body that reaches it. Find one (a body from a STEP file, one built through the public doors with a cut that an operation keeps), or say why there is none. Is its advice right?
5. The names. The same recipe gives the same names whatever the order of arena keys. Two parts of one face never tie under `Keeps`, or tie loudly. A reference to a face that is parted, joined or used up by an edit goes to the right cell or goes loudly, and never to the wrong one. No name that main gives has changed. Look for two parts that `Keeps` cannot tell apart: that would be a question for Ev.
6. `may_turn_on` for a used-up face searches on only where that can help, always ends, and gives back the first refusal where nothing helps. The refusal that a person then reads is about the real cause.
7. The cost (9 to 25 s where a refusal took 3 to 7) is the search's, and not something quadratic that a body with more cuts makes far worse.
8. The rows can go red. Mutate the search, the origins, the names and `WhichFace`. The author's mutants ran before the last changes: run the ones that matter again. `origins_stand` is an oracle of the tests: can it be fooled?
9. 1e-9, 1e-6 and 1.37e-12; bodies read back from STEP; a second shell or another verb on the result.
10. Every caller of the changed API (`MovedCells`, `ShellNaming::inner`, `FaceOrigin`), the demos and Python included, reads the new answers rightly, and none drops a `Whole` or a `PartOf` in silence.
11. The text: the README pages, the module docs and the tracker rows say what the code does.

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
