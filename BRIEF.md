You review PR 12256 of evgunter/cad (branch shell/a-slots-air-is-no-wall): a block with a groove or slot narrower than two walls can be shelled. One full review: claims to falsify, and style.

FROZEN HEAD: c0b00c0a0db6a2b180402ae0ab460c63d60605e6. Merge base with main: 71771332ab5f351d0555004815cb4252e265188c. If the branch moves, stay on this head.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md, docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), the module docs of crates/topo/src/shell.rs on the wall gates, `wall_clearance`, `moved_walls_cross` and `cavity_embedded` there, the PR's body, comments and threads, and the tracker rows that the diff touches.

BACKGROUND. `wall_clearance` refuses a shell where two nearly antiparallel flat walls stand nearer than two wall thicknesses. It could not tell the two sides of a thin wall (material between them, which cannot hold two offsets) from the two sides of a slot (air between them, where the offsets go apart). The PR clears a pair where the whole of one face's box is outside the other's plane. For a curved solid with such a pair it asks the cavity-embedding question at every scalar, which at f64 is otherwise not asked.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. No wrong body: a pair that `lies_outside` clears never has offsets that meet. Attack the tilt that the gate admits (a drift up to `t` across the pair), faces that run past their old boxes at concave edges once they are moved, faces of two solids in one body, designated (open) faces with a depth of zero, an L or U shaped face whose box says more than the face, and pairs that `moved_walls_cross` leaves to this gate.
2. That gate, and the others after it, still refuse everything that has to refuse: a real thin wall beside, behind or under a slot, in the words it had.
3. Planes that coincide to the band stay material. A slot of a few eps, and a sheet of a few eps, at each eps: which answer, and is either a wrong body?
4. A curved solid with a narrow pair is asked for its cavity, and nothing that main shells is lost by that. Is `across_air` keyed by the right thing (one solid of several), and is there a curved crossing that main refused by this gate and that now shells silently wrong, for example where the narrow pair is tilted past the drift, or the slot's own sides are curved?
5. The cost: what does the cavity question add for a large curved body with one slot?
6. `test_support::cut_block` counts the volume rightly, and `has_room` says truly where a shell must exist. The random rows go red for a wrong volume, a wrong refusal and a wrong pass.
7. Mutate: `lies_outside` with the sign turned, one way round only, a box corner left out, the coincident planes cleared, `across_air` empty. Which mutants live?
8. The same at 1e-9, 1e-6 and 1.37e-12, opened shells, bodies read back from STEP, and a slot in a body of a few hundred faces.
9. The text: the module docs, the audit table and the tracker rows say what the code does.
10. Structure. Is the climb of three rungs the simplest form? Is an answer that carries "across air" out of a clearance gate well placed?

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
