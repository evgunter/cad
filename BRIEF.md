You review PR 12060 of evgunter/cad (branch shell/reanchor-on-the-loop): "A flat cut across a joint of two rods can be pushed outward". One full review: claims to falsify, and style.

FROZEN HEAD: edd817d41294039c1cd56d5444d63904b67fe453. Merge base with main: 4c336bbfb197a56ea2880255b719ad7c5bb6abbc. If the branch moves, stay on this head.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md, docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), crates/geom-brep/README.md on O1 to O4 and on closed splines (`Periodic`), the PR's body, comments and threads, and the tracker rows that the diff touches.

BACKGROUND. Two rods meet in a closed curve, and an edge on it stores the whole loop with its own interval. The doors that move a face read the edge through a view, its own stretch of the loop, and stored that view as the new edge's curve, so a corner could not slide past the edge's old end. Now they state the edge on the stored loop, and follow the corner round it from its old parameter to the first place where the loop meets the moved plane.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. No wrong body. "The first place where the loop meets the moved plane" is always the place that the corner travels to. Attack with loops of your own: ones that turn back in height, that wave or have several tops, loops of rods of equal and nearly equal radius, off-axis and skew rods, a cone or a ball joined to a rod, a corner that starts at a top or a bottom of the loop, two edges of one loop on one flat, a flat that is tilted and not square to a rod.
2. The interval after a move is right: which arc of the loop the edge keeps, its direction, and no more than one turn, whatever chain of moves came before: out, in, past the start, right round.
3. A body moved there and back, or in two steps, is the body of the single step.
4. The two refusals on the order of the ends (`ReanchorCollapse`, `MovedCornersPass`) are said to be a guard that no pose reaches. Reach one, or say why not. Is each refusal true in its words?
5. Every door that writes an edge's curve back is in the table: offset, draft, shell, replace_face, blends, transforms. Sweep for one that is not, by another pattern than the author's. The view's accessor is gone: does any code get the same view another way and store it?
6. The other sites of the table reach no loop today, by reading. Try to reach them.
7. What main accepts it still accepts, with the same volume, for edges on loops and on open curves alike.
8. Whatever reads a stored edge (measure, mesh, booleans after the move, fillets, a second shell, the document's names) reads one whose loop runs past its interval rightly.
9. **Bodies read back from STEP.** Take each kind of body that you try natively, write it to STEP after the move, read it back, move it again, and compare. The PR says that such a joint does not move outward after it is read back, and that a row says so: check the row and its priority.
10. The rows go red when the code is wrong. Mutate the way round, the start parameter, the turn that is taken off, and the curve that is stored.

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
