You are reviewing one unit of a B-rep CAD kernel in Rust: repository `evgunter/cad`, draft PR 10816, branch `splice/joined-run-boundary`, FROZEN HEAD `ec8845c2e33d99e0eed176047b44665a9e2ce3d3`. The first thing you do is check that head out detached. Review that commit only, whatever is pushed after it.

Read first, in full: `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md`, which is binding and is the second half of your review; the PR's body and comments; the row `work/splice/a-joined-runs-boundary-meeting-is-not-read-as-its-event.md`; C5's "A curve and a face" in `crates/geom-brep/README.md`; PR 10433's body, with Ev's ruling; and the row `work/splice/a-short-span-within-the-band-from-end-to-end-is-answered-as-a-meeting-not-as-lying-on-the-surface.md` as it stands on `origin/main`. Read GitHub with `gh api` (REST only; `gh pr` does not work here).

THE UNIT. A span (a piece of an edge's curve) meets a face. Where the crossing (the root) is joined to the span's end by a stretch that is certified on the surface, the end owns the crossing (C5's end rule). Ev ruled that where the face's boundary crosses that stretch BETWEEN the root and the end, the span meets that boundary there and is split there. This unit builds it. A boundary meeting PAST the root is left as on main on purpose: Ev has ruled on that as well (PR 10825), and it is the next unit. This branch may lack that newer text. Say so if anything here makes that unit harder.

CLAIMS TO FALSIFY. The dispatcher and the author believe these. Treat each as a hypothesis, check it against the tree, and report a correction as a finding.
1. Between the root and the end, a boundary meeting is always read and split at, whichever of the two is on the face, on the plane, curved and spline lanes and at every scalar. Nothing in that shape is silent.
2. Past the root the answer is main's own, and nothing is newly silent or newly wrong.
3. `past_the_run`: a boundary meeting within the band OF the root counts as on the run. The one operation that main builds and this head refuses rests on it (a cone leaning 0.2, the seam at the root, `B ∖ A`), and so do six cone poses that now build. Is it the reading that C5 asks for?
4. `leaves_at_the_end`: the run is not read where the span is proved off the surface at the escalation from its end. Look for a curve that comes back within the band.
5. Of several boundary places on one end's run the nearest is taken, where an inside crossing with several refuses. The author reads C5 as deciding this. Does it, and does reading the pieces again find the others?
6. The plane line lane: a line with an end on the plane may be split on the boundary, and both pieces read the same face again. Does this end, and are the answers right?
7. A joined run beside a member that the boundary pass cannot read refuses first now. Every operation where that changes the answer already refused on main.
8. What was deleted (the joined walk, `RUN_PAST_THE_BOUNDARY`, `RunRead`'s sides, `Place::decide_bracket`, `Each::shared`) had no case that is now unread, and no premise that another text still cites.
9. The new rows go red when what they name breaks. Try mutants of your own, at least of claims 3 to 6.
10. The body's numbers: 22 and 23 operations newly right, 1 lost, none wrong; every red listed is main's own.

HOW. Execute; don't only read. Write probes, run mutants, and compare with `origin/main`'s own build where a claim is about main. Take volumes from arithmetic that doesn't use the kernel. The values of ε under test are 1e-6, 1e-9 and 1.37e-12 (`CAD_TOLERANCE_EPS`). The author's suites need not be rerun whole. The batteries are in `analysis/splice/joined-run-battery/`. The machine has 4 cores and limited memory: two of this unit's builds ran out of it, so build with few jobs (`CARGO_BUILD_JOBS=2`) and one heavy build at a time. No tool call may run longer than 10 minutes: put long commands in the background with a log, and run independent parts side by side.

You change nothing on the unit's branch, open no PR, and post nothing on GitHub. If you have a test row worth taking, commit it on a branch named `splice/review-10816-<something>` and push that. Put no Co-Authored-By trailer in those commits. Don't look for who or what wrote the code, don't read the author's session, and don't name your own model anywhere.

THE REPORT is sent once, when you are done, to your parent session: `mcp__claude-code-remote__send_message` with session_id `@parent`. Send nothing before it but a question that blocks you. It holds:
- a verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- the findings, numbered: MAJOR (wrong or silent answers, a lost guarantee, a false claim of substance), MINOR or NOTE. Each has a `file:line`, a confidence (sure, likely, unsure) and whether it is DEMONSTRATED (by what) or BY-INSPECTION;
- each of the ten claims in a line: held, broken or not checked, and by what you ran;
- deviations from the ruling or the row, with silent ones marked;
- the style half: its questions exercised, and its findings;
- three ratings from 1 to 5 with a line of evidence each: idiom and structure, test quality, honesty of docs and comments;
- what you ran, what you did not, and when you started and ended (UTC).
A finding with no failing case is worth sending. So is a clean result.
