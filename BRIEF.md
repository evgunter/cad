You review PR 12391 of evgunter/cad (branch shell/a-ball-and-a-wall-that-touch): the embedding question reads a ball and a flat face that touch at one shared vertex whole, from the ball's centre, so that a drafted cup with a rounded floor is certified. One full review: claims to falsify, and style.

FROZEN HEAD: c16202a64866842e2160230aeb9caf4853912139. Merge base with main: 78dee907482f8a9a9711d0e06209e9f32d870506. If the branch moves, stay on this head. The author is still running the suites at three tolerances, so a red that you meet may be new to them.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md, docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), DESIGN.md `[topology.tiers]` and `[failure]`, the embedding question in crates/topo/README.md, in crates/topo/src/injective.rs `parted_whole`, `ball_rests_on_flat`, `flat_walls_part` and what a `Certified` outcome does, in crates/topo/src/clearance.rs the walk that calls it and the reading of each part's distance to the other face that the doc comment leans on, the PR's body, comments and threads, and the tracker rows that the diff touches.

BACKGROUND. The question certifies that a solid's faces meet only where they share an edge or a vertex, up to ε. It cuts pairs of faces into cells. A wrong certificate lets a self-crossing body through, and the next PR makes every curved shell at `f64` rest on this question, so a false `Embedded` is the worst outcome here.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. No false certificate: where `ball_rests_on_flat` answers, every common point of the two FACES is within what the design concedes at a tangency at the shared vertex. Read what `[topology.tiers]` concedes, word for word. Common points can lie √(2rε) from the vertex, which is 0.28 mm for a ball of 40 m at 1e-9: is that conceded there, or only a depth beside a true tangency?
2. "An edge that comes back within the band of the other face away from the vertex is refused before any pair is read, and that refusal stands over a certificate here." The body says no row shows it. Find the code, and build the body or a unit row: another edge or vertex of the flat under the ball's own face, within the cap, not incident to the shared vertex. Include one that is a hole's loop in the flat, and one that belongs to a third face.
3. The arithmetic is safe over intervals and at a point: `down.abs()` after the sign check, `max(0)`, the root where the vertex stands near the ball's equator or outside the ball (negative under the root, NaN), a radius far smaller than ε, coordinates far from the origin, `zero_at`'s use of an enclosure that straddles the band. Anything undecided must fall back to the cells and never certify.
4. The vertex is taken from `x.boundary` alone. The two faces' stored places of one vertex can differ within ε: does the answer change with the order of the pair?
5. A `Certified { corner: true }` for the whole pair skips nothing that the cells would have refused: the turn at the vertex, a ball on the material side of the flat against one outside it (a pocket's ball against a boss's), and a pair whose faces pass through each other at the vertex.
6. The ball under the plane, and the cavity's reversed faces, read alike.
7. It answers the drafted cup at the three tolerances, at the sizes and drafts in the row and at ones that the row does not have (draft 0.01°, 45°, a cup turned off the axes, one read back from STEP). Say what is still refused.
8. "Nothing recorded got worse", and the cube of balls beside narrow flats is rightly `Embedded`.
9. The guard on `FINE_SPLITS` got weaker, as the body says. Is a better row at hand?
10. Mutate: the depth left out, the height left out, each held to its own ε, the side check left out, the shared-edge check left out. The body claims seven that go red: check them, and find one that lives.
11. Structure: `parted_whole` as one step with two cases. Is there another reading of a ball against a plane in the crate that this repeats? Does the README text say the rule before the cases?

METHOD. Execute: write probes and mutants, and measure. Check volumes against references that do not come from the code under review. Use your own CARGO_TARGET_DIR outside the checkout, and build only the crates that you need. Do not repeat the whole battery that the body lists: spend the time on what it did not try. Put probes on a branch of your own, which your prompt names, and push it. Your commits carry no Co-Authored-By trailer. About one and a half to two hours is a normal length. Send what you have by then, and say what you did not reach.

ISOLATION. Until you have sent your report, do not fetch, open or read any `shell/review-*` branch, anything under `analysis/`, `docs/opus-first-log/`, `docs/dual-review-log/` or `docs/OPUS-FIRST-LOG.md`, or another session's transcript. If you glimpse any of it, say so in the report. Do not name your own model anywhere, and do not speculate about who or what wrote the code.

THE REPORT, at most 250 lines, committed to your branch as REPORT.md and pushed, and handed back whole as your final message:
- Verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT.
- MAJOR, MINOR and NOTE findings, each with file and function, the failing input or the argument, DEMONSTRATED (say what you ran and what it gave) or BY-INSPECTION, and a confidence (sure, likely, unsure). A MAJOR is a defect that should block the merge.
- For each claim above: held, fell or not settled, and by what.
- Deviations from what the PR and its tracker rows say: reported or silent.
- The rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality (do the tests pin the real contract?); doc and comment honesty.
- A `## Style` section, as the style brief asks, naming the questions you exercised and the few findings that matter most.
- What you executed, what you did not, start and end time in UTC, and your token totals (input, output, cache write, cache read) as far as you can read them. Write "missing" if you cannot read them.

Your branch is the one your prompt names.
