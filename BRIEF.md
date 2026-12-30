You review PR 12362 of evgunter/cad (branch shell/facing-walls-are-read-by-their-faces): two flat walls near each other are read by their faces, so that a pocket's floor beside a flange's foot no longer refuses a shell. One full review: claims to falsify, and style.

FROZEN HEAD: 668765ea75eb7598671af5a5db4aca06f18dca35. Merge base with main: ead2af0cdc1301f63cb22f43c44d06e1aa9f740a. If the branch moves, stay on this head. The author is still running the suites at three tolerances, so a red that you meet may be new to them.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md, docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), crates/topo/src/shell/in_plan.rs, the wall gates of crates/topo/src/shell.rs (`wall_clearance`, `near_walls_part`, `moved_walls_cross`, `edges_apart`, `CavityGate`, `cavity_embedded`), O4 in crates/geom-brep/README.md, the PR's body, comments and threads, and the tracker rows that the diff touches.

BACKGROUND. `wall_clearance` refuses two flat faces that face each other nearer than two walls. It read their boxes in plan, grown by a wall. PR 12256 (on main) let pass a pair with air between it. This PR reads the faces' own polygons: a pair is refused at once only where a point is shown inside both, and any other pair is read again on the moved cavity, where every two edges and a corner of each have to be shown apart.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. No wrong body: a pair that passes has no common point of its two moved faces, and no crossing of flat walls is left unread between this gate, `moved_walls_cross` and `edges_apart`. The gate accepts pairs that are only nearly antiparallel, so attack the tilt: moved planes that do cross, whose line runs through both faces. "Two parallel planes hold a common point only where they are one" is the argument for exactly parallel planes; is it enough for the band's?
2. Reading "a corner of each outside the other, and all edges apart" settles disjointness for faces with holes, for a face inside another's hole, for several outer loops, for edges on circles, conics and splines between flat faces, and for a face with no corner (a disc).
3. What main refuses and must refuse still refuses, in words and figures that are true: thin necks between floor and foot, touches, a doubt at the band. Where the refusal moved from the operand to the cavity, does it still name the operand's faces and the right gap?
4. Nothing that main shells is lost: by the second reading, by its cost or its work budget, or by the cavity question now asked beside such a pair. The body admits one kind (past an acute concave corner). Find one, and say how common it is.
5. The sense and the frame of the projection: which normal, a face that looks the other way, a void's faces, two solids in one body, opened faces with a depth of zero (those move by nothing), and two opened faces.
6. The random rows go red for a wrong volume, a wrong refusal and a wrong pass. `ChartSenseMixed` is excused by name: does the excuse hide anything else? "At most one in ten may fail to build": does the seed vary, and can the floor flake? `shell_flat_parts` judges a refusal by its polygons: is that an independent reading, or the same one twice?
7. The probes in `shell5_r1_probes.rs` changed: is each change a truer row, or an expectation moved to fit?
8. Mutate: refuse on doubt left out, the corner reading left out, edges left out, one direction of the plan only, the cavity not asked. Which live?
9. The same at 1e-9, 1e-6 and 1.37e-12, sizes of a few micrometres and of some hundred metres, bodies turned off the axes and read back from STEP.
10. Structure. `shell.rs` and `in_plan.rs` read polygons in a plane: does the crate have such a reading already (point in face, edges apart, the plane's trims, the census)? Look for the copy before you decide that there is none.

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
