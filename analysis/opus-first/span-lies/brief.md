You are reviewing one unit of a B-rep CAD kernel in Rust: repository `evgunter/cad`, draft PR 11300, branch `splice/span-lies`, FROZEN HEAD `01cd27f895227d9d335602f1f3628a2f21282cf9`. The first thing you do is check that head out detached. Review that commit only, whatever is pushed after it.

Read first, in full: `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md`, which is binding and is the second half of your review; the PR's body and comments; the row `work/splice/a-short-span-within-the-band-from-end-to-end-is-answered-as-a-meeting-not-as-lying-on-the-surface.md`, its Spec included; C5's "A curve and a face" in `crates/geom-brep/README.md`; PR 10825's body and comments, with Ev's ruling. Read GitHub with `gh api` (REST only; `gh pr` does not work here).

THE UNIT. A span is a piece of an edge's curve. Ev ruled that a span within the zero band of a surface from end to end LIES in that surface (`Pose::Lies`), on every curve and surface pair, where the certificate that it does so finishes. Where it does not finish, or reads in the gap, the roots are read as on main. The row owes the pose and the readers that build on it, together, with no right result lost.

A LESSON FROM THE UNIT BEFORE (PR 10816, mended by PR 11174, which is still open). It made a contact record's reading refuse where main had called the record stale. That looked safe on one operation. In a chain of operations it lost unions that main builds, since records are carried from one operation into the next, and an unread one refuses the whole operation. Two reviews had counted such refusals and set them aside. So here a refusal where main builds or decides IS a finding, whatever band it is in, and chained operations in every order are part of the review.

CLAIMS TO FALSIFY. The dispatcher and the author believe these. Treat each as a hypothesis, check it against the tree, and report a correction as a finding.
1. `Pose::Lies` is said only of a span that is within the zero band of the surface all the way, on every pair and at every scalar. Three points and the certificate decide it. Look for a curve that leaves the band between them, and for a closed span.
2. Every reader of `Pose::Lies` means the span, and not the whole carrier. The body lists the readers and the three it mends. Look for one that it misses.
3. An end's whole stretch is read against the face's boundary, wherever the root stands (`face_reading::past_an_end`), so nothing in that shape is silent. What was deleted (`past_the_run`, `to_the_root`, `RUN_HALVINGS`, the second reading) had no case that is now unread, `Interval` included.
4. A slit of a curved face's outer loop now BUILDS (`slit.rs`). It goes beyond the row's letter. Are those bodies right: volume, census, records, the tiers, in either operand order, in a further operation, and at a seam? Is a body ever built that should be refused, and is each thing left out (a ring, a hole's slit) refused with a type?
5. A wall that leans one way by a hair and bends the other is on the side that it bends to (`slit::turns_back`).
6. `census/run_on_curved.rs` holds an edge on a curved face only between two cuts with the edge on the surface at both and the way between certified. No edge that leaves the surface over the face is held, no edge that truly runs along the face is called stale, and no record is left unread where main decides it. An edge at more than a slight angle is not asked about the boundary: does that skip lose anything?
7. The two corner readings that answer where one bound decides (`star/corner.rs`, `validate.rs`) never answer wrongly. They are read by all bodies, not only by this unit's.
8. Corners that an operand came with are read before those that the splits made on both. The body says that this changes only which refusal speaks.
9. The rows that were re-stated pinned what the ruling or the slit changes, and no guarantee was weakened to make one pass. Read each one's diff: `a_keel_on_a_bores_ruling`, `a_ruling_lying_on_a_wall`, `edges_lying_in_a_face_part_wherever_they_lie`, `crossing_equal_rods`, `a_closed_rider_lying_in_a_face`.
10. The new rows go red when what they name breaks. Try mutants of your own, at least of claims 1, 3, 5 and 6.
11. The body's numbers: no operation that main builds is lost, no volume is wrong, and every red listed is main's own. The batteries, the chains and the bars, and the rows at 1e-6 and 1.37e-12, ran before the last merge of main (`21697ef9ad`).

HOW. Execute; don't only read. Write probes, run mutants, and compare with the build of main that is merged in where a claim is about main. Take volumes from arithmetic that doesn't use the kernel. Unite and subtract three and more solids in every order, with bystanders that touch, nearly touch, rest on and cross the faces that this unit changes, on curved walls first. The values of ε under test are 1e-6, 1e-9 and 1.37e-12 (`CAD_TOLERANCE_EPS`). The author's suites need not be rerun whole, and the slow sets of `sweep` and `editor-core` are run by others. The batteries are in `analysis/splice/`. The machine has 4 cores and limited memory: build with `CARGO_BUILD_JOBS=2`, one heavy build at a time. No tool call may run longer than 10 minutes: put long commands in the background with a log, and run independent parts side by side.

You change nothing on the unit's branch, open no PR, and post nothing on GitHub. If you have a test row worth taking, commit it on a branch named `splice/review-11300-<something>` and push that. Put no Co-Authored-By trailer in those commits. Don't look for who or what wrote the code, don't read the author's session, and don't name your own model anywhere.

THE REPORT is sent once, when you are done, to your parent session: `mcp__claude-code-remote__send_message` with session_id `@parent`. Send nothing before it but a question that blocks you. It holds:
- a verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- the findings, numbered: MAJOR (wrong or silent answers, a lost guarantee, a lost operation, a false claim of substance), MINOR or NOTE. Each has a `file:line`, a confidence (sure, likely, unsure) and whether it is DEMONSTRATED (by what) or BY-INSPECTION;
- each of the eleven claims in a line: held, broken or not checked, and by what you ran;
- deviations from the ruling or the row, with silent ones marked;
- the style half: its questions exercised, and its findings;
- three ratings from 1 to 5 with a line of evidence each: idiom and structure, test quality, honesty of docs and comments;
- what you ran, what you did not, and when you started and ended (UTC).
A finding with no failing case is worth sending. So is a clean result.
