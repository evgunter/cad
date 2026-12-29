You review PR 12187 of evgunter/cad (branch shell/slantwise-arc): an arc that leaves a shared corner at a slant no longer reads as walls that cross. One full review: claims to falsify, and style.

FROZEN HEAD: 979c0c0471e86f2308aa676ef3f76ea1d5591652. Merge base with main: 56f1beb5163e2fac8a5acdc0599eef9edac9452d. If the branch moves, stay on this head. A merge of main will follow it, with one conflict in a test list.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md, docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), the tracker row that the diff touches, and docs/predicate-dimension-audit.md on the readings that it names. The PR's body is a placeholder: its author's report stands below in its place.

BACKGROUND. When a shell moves every flat wall in, a gate in crates/topo/src/shell.rs (`OffsetsCross`) asks of each two moved walls whether they cross, by cutting both along the line L that their planes share. An arc of a wall's edge used to be split into pieces until each piece's ball missed L, which never ends where the arc starts at a corner that stands on L and leaves it at a slant. The gate then refused bodies whose walls do not cross: slim cones cut to a wedge or bitten. Now a corner on L counts once, at its own place, and a piece that is shown to leave its corner for good (`ArcPiece::sure_height`) adds nothing else.

THE AUTHOR'S REPORT. 400 seeded bodies: 59, 55 and 57 more build at 1e-9, 1e-6 and 1.37e-12, none lost, none changed. A second family, a pocket in a cone's base against a tilted step cut in its side, 60 bodies at eleven walls each: past the wall at which they meet by a closed form, 360 poses and none builds, 339 refused by this gate; under it 297 of 300 build to the closed volume, the nearest 1.1e-7 short of meeting. In wedges, frusta and bitten cones another refusal always speaks first, so the gate alone holds only walls that share no face.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. The gate lets no crossing through that it refused before. This is what matters most: at f64 nothing after it asks whether a cavity crosses itself, so a miss is a wrong body in silence. Look for two walls that really cross and that it now passes, with a check of your own for the crossing: a corner on L whose arc comes back to L later, an arc that is concave towards L, both edges at the corner arcs, two corners on L on one wall, a corner on L of both walls at once, an arc that is a whole loop with one corner, holes in a wall.
2. `sure_height` is a true lower bound: the slope at the corner, half of a bound on the second derivative, a crease, a rational or an ellipse carrier, a piece whose window is the whole edge, a reversed one. The proof in its doc is right, and the bound comes in the units that it is read in.
3. The corner's place is known to the band only. The doc says that the stretch up to `band * cot(angle)` may be counted with the wrong side, and that an overlap there is no deeper than the band. Is that so, for both walls, and when two such errors meet?
4. A corner counts once, by its two edges together: right for edges that leave to one side, to opposite sides, along L, straight and arc mixed, and where a neighbour corner is on L too. Red where a corner on L is read in band rather than Zero?
5. The place of a crossing at a corner is the corner's own height. What if the two walls hold the same corner in two orders, or read it by two planes?
6. A piece left undecided only grows the set, so it can refuse and never let pass. Is that still so with the new reading first?
7. Nothing refuses now that built before, and nothing that is refused rightly changed its words. Main's rows and a family of your own.
8. The time: the 400 bodies, or a part of them, against main.
9. The rows go red when the code is wrong. Mutate the slope, the bend, the corner's place, the halving, `on_line`, the order of the two attempts. Which mutants live?
10. Structure. `Stand`'s three flags and `PieceWay`: is there a simpler form? Does the gate's doc say what it does in a length that a reader will read? Is anything here already done by `geom_brep` (a line against an arc, a half plane against a curve)?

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
