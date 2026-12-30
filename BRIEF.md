You review PR 10930 of evgunter/cad (branch shell/tangent-rim): an opened shell can end its walls square. One full review: claims to falsify, and style. Another reviewer has this same brief and works at the same time; neither sees the other's report.

FROZEN HEAD: 7fc23eb07f284cc9afb2ce97383804c3559c3807. Merge base with main: 6d13b58b2e2053af4ee381cd1b83b5dd2ab09c29. If the branch moves, stay on this head.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md, docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), O4 (*Opened*) and what stands round it in crates/geom-brep/README.md, the module docs of crates/topo/src/shell.rs, crates/topo/src/shell/square.rs, crates/topo/src/shell/outline.rs and crates/topo/src/square_end.rs, crates/editor-core/src/names/README.md, the PR's body, comments and threads, and the tracker rows that the diff touches.

BACKGROUND. A shell hollows a body with a wall of one thickness, and an opened shell leaves one or more faces out. How the walls end at such a mouth is the author's choice, ratified as O4: flat (on the opened face), square (straight in from the wall's own edge) or mitred (not built). This PR builds square. It was reviewed once, on an older head and under another definition, in which ends could rise above the opened face; the body has a table of what became of each finding. The code is largely new since, so review the whole of it and not the difference.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. The ends are what O4 says, for every mouth: straight in from the edge along the kept face's own normals, or on the opened face where the moved face meets that first. The result never leaves the body, and no wall is thinner at its end than its thickness.
2. No wrong body. At f64 nothing asks whether a shell's cavity crosses itself, so tier 3 is no witness: compare with a volume or a section that does not come from this code. Try what the PR did not: two mouths near each other; ends that meet or pass across a narrow mouth; a hole, a boss, a void or a second solid close under a mouth; a mouth with an inner loop; a mouth on a cavity's own wall; walls that lean by a little; long thin walls; a mouth of many short edges.
3. An opening made flat is as it was: body for body, name for name, refusal for refusal, and at the same cost. So is a closed shell.
4. The refusals. Each reason of `NoSquareEnd` is true where it is given. `NoFlatEnd` offers square only where square opens, at each ε apart from what the body says of 1e-6. `SquareEndUndecided` is given only where the band leaves it open. The advice works, and no two refusals send a person back and forth. No panic, for any set of opened faces.
5. The corners: ends at different heights where a round wall meets a flat one (an ellipse or a hyperbola), where the two walls are smooth to each other, or nearly level; an edge that is straight to the band but no ruling of its wall. These are the author's least sure points.
6. The hollow is made in one of two ways, with the opened faces where they stand or moved in first. Both give one body wherever both build, and the choice between them never turns a body that builds into a refusal.
7. The names: `WallEnd`, `EndCorner`, `EndRunOn`, `EndSide`. The same recipe gives the same names whatever the order of arena keys. A reference that an edit moves goes to the right cell or goes loudly, a change of mode included. No stored name has moved.
8. What follows the shell: STEP out and in, a split, a union, a measure, a mesh, a second shell. The body names what an uneven cup loses; is that all, and is its extent told truly?
9. The rows can go red. Mutate the end's direction, its height, the corner's step, the undecided arm and the choice of way.
10. 1e-9, 1e-6 and 1.37e-12.
11. The callers: the kernel and Python require the mode and have no default, and the GUI starts at square. A document stored before opens as it did. The GUIDE, the stubs and the tour say what is built.
12. The text: O4's *Not yet* lists every refusal that a user can meet, with a row behind each; the body's table of old findings is true, "moot" above all; the module docs say what the code does.

METHOD. Execute: write probes and mutants, and measure. Do not repeat the battery that the body lists: spend the time on what it did not try. Put probes on a branch of your own, which your prompt names, and push it. Your commits carry no Co-Authored-By trailer. About two hours, waits for the machine not counted, is a normal length. Send what you have by then, and say what you did not reach.

ISOLATION. Until you have sent your report, do not fetch, open or read any `shell/review-*` branch, anything under `analysis/`, `docs/opus-first-log/`, `docs/dual-review-log/`, `docs/OPUS-FIRST-LOG.md` or `docs/DUAL-REVIEW-LOG.md`, or another session's transcript. If you glimpse any of it, say so in the report. Do not name your own model anywhere, and do not speculate about who or what wrote the code.

THE REPORT, at most 250 lines, as your final answer, and also committed to your branch as REPORT.md:
- Verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT.
- MAJOR, MINOR and NOTE findings, each with file and function, the failing input or the argument, DEMONSTRATED (say what you ran and what it gave) or BY-INSPECTION, and a confidence (sure, likely, unsure). A MAJOR is a defect that should block the merge.
- For each claim above: held, fell or not settled, and by what.
- Deviations from what the PR and its tracker rows say: reported or silent.
- The rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality (do the tests pin the real contract?); doc and comment honesty.
- A `## Style` section, as the style brief asks, naming the questions you exercised and the few findings that matter most.
- What you executed, what you did not, start and end time in UTC, and your token totals (input, output, cache write, cache read) summed from your own transcript, counting each message id once. Write "missing" if you cannot tell which transcript is yours.
