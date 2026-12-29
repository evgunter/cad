You review PR 12209 of evgunter/cad (branch shell/one-reach): "A slanted hole's loop is followed whole, so the rod it runs through shells". One full review: claims to falsify, and style.

FROZEN HEAD: 49b1b77b93c393b894315b07bc2efa3bb5e85e61. Merge base with main: 90369c243ad37f2857317cbcaabd7940501ea3d5. If the branch moves, stay on this head.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md, docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), crates/geom-brep/README.md on C7 and on the pair section, the PR's body, comments and threads, and the tracker rows that the diff touches.

BACKGROUND. When a face moves (a shell, an offset, replace_face), each edge is found again on the section of its two moved walls. That section used to be followed inside a ball about the one edge (crates/topo/src/replace_face.rs), which could cut a loop open. Now the pair's whole section is read once, over a ball given in closed form (`geom_brep::pair_section::whole_section_ball`), where the section is bounded. Near the edge is what is left for the rest, in `read_across`, with a cut loop known as cut (`CutOpen`).

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. The ball holds the whole section, for every pair and pose that it answers for: slants down to about a degree, axes that meet and that do not, equal radii, a cone's two sheets, an apex inside or near the other wall, a radius of 1e-4 beside one of 1e3, any order. It answers `None` and not a small ball where the section is not bounded or not decided so. Derive the bound yourself.
2. No wrong body where main refused or was right. With the whole section read, more candidate branches are there to pick from. The body says that a hole's other mouth can never be picked alone. Attack that: tapered holes and bosses, mouths that vanish or run into one as the wall moves, a hole that breaks out of the side, equal rods, a face that has edges on both loops, more than two loops.
3. A disclosed cost: 8 of 100 blind holes give a cavity that crosses itself in silence, 5 on main. It is main's gap (`the-f64-cavity-gate-refuses-thirty-two-valid-shells`). Is that the whole of what this PR adds to it? Draw other families, with a check of your own that the cavity does not cross itself, and compare with main.
4. Nothing that main shells refuses now, at 1e-9, 1e-6 and 1.37e-12, with a family of your own, native and read back from STEP.
5. `CutOpen` is said exactly where a loop was cut and that is the reason, and its words are true. It counts as `EndsOf` in the loop that takes cuts off a face, and where it was refused first it stands whatever another turn refuses. Is there a body where that hides the refusal that a person could act on?
6. An edge on a cut loop is placed only if both ends are on the part that was read and it runs forward there (`on_the_part_read`). Can that give the wrong arc of the loop?
7. `read_across`'s order: the whole first and final, then near the edge at 1, 1.25, 1.75 and 3 times. Is a verdict in band ever lost, or a refusal of the whole reading passed over in silence that should have been told? Do the widths still earn their place?
8. The time: 0.17 to 0.14 s an edge on drilled rods, and up to 3 times slower for rods fused a few degrees apart. Measure both, and look for something worse between.
9. The far-loop proof in `offset_derive::continuing` is right as written.
10. The rows go red when the code is wrong. Mutate: the ball's radius (half, and ten times), the whole ball taken away, `of_loops` false, `CutOpen` out of `EndsOf`, the forward test. Which mutants live?
11. The rows closed are really answered, and README, audit table and tracker rows say what the code does.
12. `CutOpen` has no known body that reaches it: a unit row makes the whole reading refuse. Can the whole reading of a bounded section fail at all? Find a body, or argue that the cause and its reading should go.
13. `a_hole_at_a_degree_shells` and the unit row that holds `CutOpen` were run against no mutant. Do they go red?
14. The author says that two fused rods of like size at 1 to 5 degrees are slower, at worst 14 to 65 s, and has not told this branch's share from main's. Tell it.
15. Structure. Is one function the one place that says which ball a section is read over? What of the reading over again (`wider_than`, `past_its_reading`)? Is `MovedEdgeCause` in need of both `OffItsReading` and `CutOpen`?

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
