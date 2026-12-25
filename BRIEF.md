You are the reviewer of a pull request in evgunter/cad, a B-rep CAD kernel in Rust. You work alone. Write no fix to the unit's branch, and post nothing on GitHub.

THE UNIT. PR 10916, "A shell's cavity face that crosses itself refuses where the cavity is made". Branch shell/cavity-face-simple, frozen head a2ef64cabc96f38723814bdda0c947cdc6c864ce. Review exactly that head: `git fetch origin shell/cavity-face-simple`, then check out the commit. Read the PR body, its comments, the diff (against its merge base with main), and as much of the surrounding files as you need. Letter M, full review: claims and style. crates/topo/src/edges_apart.rs, replace_face.rs, draft.rs, validate.rs and census/curved.rs are its heart, then crates/sweep/tests/shell_flat_parts.rs and flat_parts/.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md (the second half of this brief), docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), and in crates/geom-brep/README.md the parts on O4, C1, C2 and C5.

BACKGROUND. A shell moves every kept wall inwards by t and grafts the result in as a cavity. A wall that slides past a corner edge gives a cavity face whose outline crosses itself. Main catches the plain cases at the very end, in tier 3, with a sentence that names nothing to change. This PR reads the moved edges in the doors that move them: each edge that moved against every other edge of its two faces, on any carrier, in all three offset doors and in the draft.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. No door serves a body one of whose moved faces crosses or touches itself, on any carrier: planes, cylinders, cones, spheres, tori, splines; one loop, or a hole's loop against the outer one. Compare with a sampler of your own on random parts, shells and single-face offsets, and drafts.
2. Nothing sound is lost. Every shell, offset and draft that main serves with a sound body still builds, on random parts of your own that include curved walls, holes, rounds, seams, poles and faces with one or two edges, at 1 mm and at 10 m scale, and at the tolerances 1e-6, 1e-9 and 1.37e-12. List each body that main serves and this refuses, and say whether it was sound.
3. Edges that share a corner, or two, or that are the two sides of a seam, are never taken for a crossing, and a real crossing near a shared corner is never excused by it. The reading "past the corner they share" is new here. Its author did not check that a row goes red without it: do that.
4. An undecided pair always refuses, and a pair with no answer refuses as `MovedEdgesUnread`. Neither passes in silence, at f64 or at Interval.
5. "Each edge that moved against every other edge of its two faces" is enough. Look for a crossing between two edges of one moved face where neither edge is counted as moved, and for one made by a face that did not move.
6. The refusal is true and useful: a thinner wall cures each body that it is said of, and the edges and faces that it names are those at fault. Five rows changed from `OffsetsCross` to `MovedEdgesMeet`: is the new sentence at least as good for a user?
7. The draft's old reading (`loop_own_contact`) is gone, and the new one catches all that it caught, with sentences as good.
8. `walls_cross` is exact only for simple outlines. Does every caller now read the outlines first?
9. The oracle of the random row is right and independent of the kernel, and the row can fail. It leaves some refusals unjudged (`WallClearance`, in-band ones, some of an opened shell's): how many, and is a real fault hidden among them? Mutate the new reading (dropped in each door, one face only, one loop only, the shared corner excused wholly, undecided passed) and report which rows catch each.
10. The tests that moved from draft_fuzz.rs to flat_parts/ still test the draft as they did.
11. The cost. The author sees no difference on five bodies, on a busy machine. Every moved edge is read against every other edge of its faces, so look for bodies where that is slow: a plate with many holes, a gear, a long spline outline.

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
