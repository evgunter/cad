You are one of two reviewers of a pull request in evgunter/cad, a B-rep CAD kernel in Rust. You work alone. Write no fix to the unit's branch, and post nothing on GitHub.

THE UNIT. PR 10256, "Shell a box with some of its edges rounded, closed and open at the top". Branch shell/rounded-box, frozen head f4e61c30dac04f43c5285105aafe3ad66317de91, base main. Review exactly that head: `git fetch origin shell/rounded-box`, then check out the commit. Read the PR body, its comments, the diff against its merge base with main, and as much of the surrounding files as you need. Letter H, dual review, full: claims and style.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md (the second half of this brief), docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), and the offset section (O1 to O5) of crates/geom-brep/README.md.

BACKGROUND. To shell a body is to subtract its inward offset: every face moves inward by t and each edge and corner is found again where the moved surfaces meet. `shell_open` then opens chosen faces. A body whose faces all turn about or run along one axis takes the axial door (offset_axial.rs). Others take the general one (offset_derive.rs, replace_face.rs). What opening means beside a tangent neighbour is a separate design question, on PR 10226. That refusal here is intended, so do not review it.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. `offset_derive::nearest` picks the right branch when it measures an arc on its own span. Try: spans that wrap a period, a closest point at or beyond an arc's end, two arcs that share a node nearest the old middle, and the three other callers of `whole`. Can dropping the span AFTER the choice (only the curve is returned) give an edge that runs along the wrong arc?
2. `replace_face::solve_corners`'s new block, with `line_crossing`, places a corner only where the corner is. It counts the surfaces of both edges as covered without measuring them there, and it takes a line and a carrier as crossing within the tolerance. Is there an input, valid before the move, for which it gives a wrong corner that builds and passes `validate_geometric`? Is a candidate skipped by `continue` ever one that should have refused? Does the answer depend on the order of the edges?
3. `read_ends` setting a tangent witness to the new middle can only make a true description. Is there a case where the edge is no longer a tangency after the move and the new witness hides that?
4. `offset_axial::solve_corner` carries the azimuth only where the wall really still touches the round. `touches` is read from any tangent pair at the vertex that names the plane. Can that pair be with a surface other than the profile solved here? What happens for thicknesses near, at and past the round's radius, for a concave round (a fillet in an inside corner), and for a face moved alone by a different distance?
5. "Whichever of its edges are round": the body says this of the sharp-topped block, and the tests try five selections. Try others: two opposite bottom edges, two or three vertical edges, a vertical edge with one bottom edge, unequal radii at one corner, and t close to, equal to and above the radius. Each must build a right solid or refuse with a true sentence. Check volumes independently.
6. The same block shelled when it is turned to a generic pose and moved far from the origin, and at the Interval scalar, answers as it does here, or refuses.
7. The tests go red when the code is wrong. Mutate each of the four changes separately and report which rows catch it. Is the closed form in the tests independent of the code, and right?
8. The verification and the two sweeps that the body reports are true, and what the sweep patterns could not match hides nothing.

METHOD. Execute: write probes and mutants, and measure. Use your own CARGO_TARGET_DIR outside the checkout. Build topo and sweep only. Do not repeat the whole battery that the body lists: spend the time on what it did not try. Put probes on a branch of your own , which your prompt names, and push it. Your commits carry no Co-Authored-By trailer.

ISOLATION. Another reviewer reads the same head at the same time. Until you have sent your report, do not fetch, open or read any other `shell/review-*` branch, anything under `analysis/`, `docs/reviewer-compare-log/`, `docs/dual-review-log/` or `docs/REVIEWER-COMPARE-LOG.md`, or another session's transcript. If you glimpse any of it, say so in the report. Do not name your own model anywhere, and do not speculate about who or what wrote the code.

THE REPORT, at most 250 lines, sent as one message with the claude-code-remote `send_message` tool to session session_01VyvYnLKk5qkbVKjPSsczhp (load it with ToolSearch if needed), and also committed to your branch as REPORT.md:
- Verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT.
- MAJOR, MINOR and NOTE findings, each with file and function, the failing input or the argument, DEMONSTRATED (say what you ran and what it gave) or BY-INSPECTION, and a confidence (sure, likely, unsure). A MAJOR is a defect that should block the merge.
- For each claim above: held, fell or not settled, and by what.
- Deviations from what the PR and its tracker rows say: reported or silent.
- The rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality (do the tests pin the real contract?); doc and comment honesty.
- A `## Style` section, as the style brief asks, naming the questions you exercised and the few findings that matter most.
- What you executed, what you did not, start and end time in UTC, and your token totals (input, output, cache write, cache read) summed from your own session transcript under ~/.claude/projects, counting each message id once. Write "missing" if you cannot read them.

Your branch is the one your prompt names.
