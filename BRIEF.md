You review a pull request in evgunter/cad, a B-rep CAD kernel in Rust. You are its only reviewer. Write no fix to the unit's branch, and post nothing on GitHub.

THE UNIT. PR 11538, "A rod with a slanted through hole shells". Branch shell/drilled-rod-vertex, frozen head 29d3fbfd0b84e0cb7b422b43b3be8ccef3db931d. Review exactly that head: `git fetch origin shell/drilled-rod-vertex`, then check out the commit. Read the PR body, its comments, the diff (against its merge base with main, 6530dffcc5), and as much of the surrounding files as you need. Letter M, a single full review: claims and style. crates/topo/src/offset_derive.rs (`kept_root`) and crates/topo/src/replace_face.rs (`past_its_reading`, `on_its_turn`, `corners_in_order`) are its heart.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md (the second half of this brief), docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), the parts of crates/geom-brep/README.md on O4 and on C1 to C3, and the tracker rows that the diff touches.

BACKGROUND. A shell makes a cavity by moving each wall of a solid inward by t, and each corner and edge is found again on the moved walls. Where a hole crosses a rod at a shallow slant, their loop is long and thin, and its corners move far compared with its width. Three readings did not allow for that: how far along a section to look, which of a line's two crossings of a wall a corner keeps, and which turn of a closed curve a corner is named on. PR 11443, which is reviewed separately, builds on this and lets a seam slide past another; here that still refuses.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. The bodies are right. For drilled rods of your own choice (slants from 15 to 90 degrees, hole radii from thin to nearly the rod's, axes that do not meet, two holes, a blind hole, a hole in a cone or a tapered hole, seams at any angle, thin to thick walls) the shelled volume agrees with a reference that does not come from the code under review. Test points for membership near the loop's tips too: a volume alone has passed wrong bodies in this repo.
2. `kept_root` never gives the wrong crossing in silence. It takes the first crossing of the corner's own sense from the seed. Attack: a line that crosses the wall more than twice (a torus, a spline wall, a cone's two nappes), an old corner near a touch, a seed past both crossings, a closed carrier, a wall that moves outward and not inward, a face moved alone and not a whole shell.
3. An offset turns no surface over, so the sense is kept. Is that so at every caller: a wall moved past its own axis, a cone past its apex, a move that is no offset?
4. `past_its_reading` reads the section again over a wider reach. Can the wider reach let in another branch, another loop, or the far part of the same loop, and be believed? Does it end?
5. `on_its_turn`: the arc between two corners is the one that holds the old edge's middle and none of the loop's other arcs. Try loops with one, two, three and four corners, arcs longer than half a turn, and corners that nearly touch. A wrong arc must refuse.
6. `corners_in_order` now also refuses corners more than a turn apart. Does it refuse a body that main offsets, at any door that shares it?
7. The 15 refusals of the 60 cases are right: the two seams do pass each other from t = 0.23 mm on. Work it out for yourself. Look also at refusals outside that grid: is each one's sentence true, and are its ways out real?
8. **Bodies read back from STEP.** The reader states seams and arcs by records of its own, and two of this repo's recent changes failed there only. Take each kind of body that you try natively, write it to STEP, read it back and shell it, and compare.
9. Nothing that main builds is lost or changed. Compare main (6530dffcc5) and head on a random survey of your own (tees, crosses, drilled rods, opened shells, single faces moved in and out), and list each body that one builds and the other does not, and each whose volume differs.
10. The rows go red when the code is wrong. Mutate each of the three mends, the side that `kept_root` reads, and the test that an arc is the edge's own, on this head: the author's mutants ran before the last merges.
11. The cost. Time the shell of a plain rod, a tee and a drilled rod in release, on main and head.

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
