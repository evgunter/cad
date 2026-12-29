You review PR 12068 of evgunter/cad (branch shell/opening-mode): "Whoever opens a shell now says how its walls end beside the opened faces". One full review: claims to falsify, and style. It is mostly an API and a document format, so weigh the shape of the types and the words as much as the behaviour.

FROZEN HEAD: 224c97e56478cbf46bd026f9f52c3bef1e1fc176. It is stacked: its base is shell/re-entrant-opening at f46964102dd (PR 11528, under review by someone else and not your subject). Your diff is `git diff f46964102dd..224c97e564`.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md, docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), docs/DESIGN.md (above all [unrepresentable], [intrinsic.no-guess], [intent.stored], [one-way], [loud-failure]), crates/geom-brep/README.md O4 *Opened*, the body and comments of PR 10989, where Ev decided this, the PR's own body and comments, and the tracker rows that the diff touches.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. An opening without a mode, a closed shell with a mode, and an opening of no faces cannot be written at any layer: the kernel, the recipe's node, the document on disk, the wire, Python and its stubs, the GUI's state. Try to write each, by hand-made JSON too.
2. Nothing in the kernel, the document or Python has a default, and no layer fills a mode in for the author in silence. The GUI alone starts at one.
3. One type carries the mode, and no layer restates its list by hand. Is `Opening` the right home and shape, now that square and mitred will each bring their own refusals and names? Would you have done it so?
4. A document that says nothing of a mode is refused with words that let its author repair it by hand: follow them for a closed and for an opened shell, and load the result.
5. Changing the mode is an edit like any other: undo and redo, the content key, evaluation again, two people's edits merged, the edit log replayed. Names of the rim's faces survive wherever the face does, and a name that no longer has a face says so.
6. Square and mitred refuse by name before the body, the faces or the thickness are read, from every door, and nothing else is refused so.
7. `NoFlatEnd` is true wherever it is raised, its two causes are not confused, and it hides no refusal that said more. "It refuses nothing that opened": survey it. Is its advice followed by success?
8. Bodies, volumes and names of everything that opened before are the same.
9. The refusal of a draft with no walls at insert, the other behaviour that moved, loses nothing that anybody could do before.
10. The GUI: read its code for the choice's state when faces are added, removed and all removed, when another shell is selected, and on an existing opened shell. Look at a picture that you take yourself, if the viewer runs for you.
11. **Bodies read back from STEP** open in flat mode as they did.
12. The rows go red when the code is wrong: a mode dropped on the wire, a default put in, a content key without the mode, the two causes swapped.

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
