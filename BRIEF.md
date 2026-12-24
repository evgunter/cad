You are the reviewer of a pull request in evgunter/cad, a B-rep CAD kernel in Rust. You work alone. Write no fix to the unit's branch, and post nothing on GitHub.

THE UNIT. PR 10829, "A drafted cup with rounded corners shells at any size: a touch is read as a touch". Branch shell/touching-newton, frozen head ba985d69caed653ea498164e92db39912a35dd1c. Review exactly that head: `git fetch origin shell/touching-newton`, then check out the commit. Read the PR body, its comments, the diff (against its merge base with main), and as much of the surrounding files as you need. A full review: claims and style.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md (the second half of this brief), docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), and in crates/geom-brep/README.md the parts on C2 and O4 and on a curve against a face (`curve_face::pose`).

BACKGROUND. To shell a body, each wall moves inward and each corner moves to where its edges now cross the moved walls. A Newton search places a corner along an edge. Where the edge only touches the wall, the search stops short of the touch and used to read a crossing there, and the shell refused. Now the search's end is first asked whether it is a touch.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. Only a touch is read as a touch. A true crossing that is shallow, steep, near the end of the asked stretch, or one of two close together keeps its answer, but for a dip within the tolerance. Search for a crossing that is now lost, with every pair of carrier (line, circle, ellipse, spline, marched section) and wall (plane, cylinder, cone, sphere, torus, spline).
2. "Dips by no more than the tolerance" is the only answer that changes. The body says that the two roots of such a dip stand up to sqrt(2*r*eps) from its middle, 9 um at a radius of 40 mm. So a body that main shelled can now refuse, or can get a corner that stands that far from where it stood. Which is it? Build whole bodies with such dips and see: does one that main shelled well now refuse, or come out invalid?
3. "A touch places nothing": the corner stands where its other edges cross. What if both edges of a corner touch, or all three do, or the corner has only two edges? Is every one of these a refusal that says something true, and never a corner put at a guess?
4. The stretch asked over: a line's reach, and a whole turn of any other carrier. Another touch or crossing elsewhere on that stretch does not decide the answer for this corner. Attack this one hard: a circle that touches the wall on one side and crosses it on the other, a line that touches a torus and crosses it further along.
5. An undecided pose falls back to the Newton's answer in silence. The author logged none. Is that fallback right, or does it hide a decision in the band that the project's rules (fail loud) want refused?
6. Nothing else in the workspace that calls `analytic_root` or the offset's corner reader changes its answer without saying so: the axial door, the split, `draft_faces`, blends.
7. The cost is small: one pose for each root. Measure shells in release on main and here: a plain box, a box with rounded edges, a pipe tee, a drafted cup.
8. The table of what shells holds beyond the author's poses: cups with unequal drafts on their walls, unequal corner radii, a cup turned to a generic pose and moved 10 m from the origin, scales of 1 mm and 60 m, outward and inward drafts, thin and thick walls. Check volume by a closed form or a mesh of your own, validity at rest, and a closed mesh. A volume and tier 3 alone have passed wrong bodies in this repo.
9. The rows go red when the code is wrong. Mutate the change (always a touch, never a touch, the wrong stretch, the graze not required of the other edge), and report which rows catch it.

METHOD. Execute: write probes and mutants, and measure. Check volumes against references that do not come from the code under review. Use your own CARGO_TARGET_DIR outside the checkout, and build only the crates that you need. Do not repeat the whole battery that the body lists: spend the time on what it did not try. Put probes on a branch of your own, which your prompt names, and push it. Your commits carry no Co-Authored-By trailer. About one and a half to two and a half hours is a normal length. Send what you have by then, and say what you did not reach.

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
