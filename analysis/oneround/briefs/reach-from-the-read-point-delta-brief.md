# Delta read: PR 7661 (`oneround/reach-from-the-read-point`), the fix pass X1 to X10

You reviewed this unit on `db2c9362e2` (APPROVE-WITH-FIXES, no MAJOR, nine MINOR; your report at `4024d8ae0` on `oneround/reach-from-the-read-point-review`). Its fix pass is in. Read it on the FROZEN head `3d6aa98822625a79a92f8e16cd2520b727895c66` (whatever is pushed later). That head also holds the unit's follow-up of before your report was adjudicated (part two filed as its own row; sweep's blend battery reading the nearer link's reach from the junction's point; `parallel_reading`'s first row) and a merge of `origin/main` at `812374b83a`, 441 first-parent commits, with four conflicts the lane resolved. The account's usage limit stopped every session from 2026-11-24 to 2026-11-30; the pass straddles it. A short read: the fixes and the merge, not the unit again. The same rules hold: your branch `oneround/reach-from-the-read-point-review`, pushed as you go (at least hourly); never push to the unit's branch; your own `CARGO_TARGET_DIR` outside the checkout, set in every cargo call; no waiters or background chains, a long job `setsid`-detached and polled in the foreground; no trailer in your commits and no model named anywhere; do not look at any other session; no helper subagent on a model other than your own, and any helper named in your report with what it did. GitHub is reachable through `gh api` REST only (`gh api repos/evgunter/cad/commits/<sha>/check-runs?per_page=100`, `…/actions/jobs/<id>/logs`); never read the PR's thread or body for anything but check runs. No hosted run had concluded on the frozen head when this was written; your own runs are the evidence.

## What you are asked

Section A is how your findings were ruled. Section B is the implementer's report of the pass. Both are claims. For each of X1 to X10: is it carried out on the tree as section B says; did the fix mint a fresh instance of what it closes (`docs/prompts/reviewer-style-lane.md`, the stance's last bullet); does anything you raised remain open. Report a ruling you think wrong as a finding.

Falsify by execution, these above all:

G1. **The import's admissions (X4, X5).** `build_vertices` now hands `root_along` the file edge as a span of the CHOSEN carrier (`span_on`: the feet of the printed ends, the arc holding the middle's foot), falling back to the printed edge "only where the feet don't resolve"; on an escalation `rooted` keeps the first escalation and goes on through the vertex's other edges and faces, and "if none roots, `build_vertices` refuses the file (`escalated_at`, naming the vertex)". The lane says the head can still refuse what the base admitted in two ways (an uncoverable chosen span; the line closed form exactly at a threshold) and that "no valid file the base imported was found refused on the head" (per `root_on` call, chosen span against printed region: no move in 22,798 calls at 1e-9, 22,699 at 1e-12, 86,658 in step-import's slow set with the tier-gate corpus). **A valid STEP file that the base imports and the head refuses is the finding that matters most here** (it would go to Ev before the unit lands). Build files aimed at it: a line edge against a plane where the printed edge is a bulged spline and the chosen line's span has an end whose foot does not resolve (the fallback); a vertex whose only rooting edge escalates; a chosen span the cover refuses; the closed form at its threshold from both sides. And the converse the lane claims as a gain: its row's case, where the base levered at the printed spline's D = 2, read 1.6e-9 in band and REFUSED, and the head serves the graze: is the head's graze right there (judge it against something exact), or did a refusal that was right become an admission.
G2. **Poison (X3, X4, X6).** "A non-finite reach now escalates; it is never served as a graze", and the Newton "reads each point it stands at once, root included: one helper, from below, non-Positive → graze". Plant a poisoned cover, a NaN iterate and an infinite reach at `root_along` and at STEP import's `root_on`: is any served as a decided graze; what does "non-Positive" include (Zero, Negative, Indeterminate, an `Err`), and is a graze the right answer for each.
G3. **X1's rows and mutants** (the ray row red on M4a, M4b, M4e at both doors; the arc row, a radius-10 circle tilted 1.2e-9, red on M4c) and the deletion of `circle_crossings` ("tests only"; its four test readers call `circle_crossings_to` with `taken = None`): confirm no production caller was lost and re-plant the mutants; add your own in the unsound direction at each converted trace site.
G4. **X2.** `trace::ray_crossings` is converted and "editor-core's trace marks reach it in no ci test, so that consumer is unpinned". Reach it: through editor-core's trace marks, a pose where the old too-long arm and the new reach differ in verdict; or say why it cannot be built. A converted read with no row at its one production consumer is the class this unit was reviewed for.
G5. **X8, not converted, on an argument, with a design note.** `parallel_reading`'s definite sign "is acted on (it sends the pair to `crossing_reading`, never to the overlap reader). Its question is over both spans. An overlap-length arm would read every square crossing parallel." Row `the_parallel_screens_definite_sign_reads_the_shorter_span`. And: "on a short partial overlap within the band, the pair gets a crossing (a point), not an overlap record. Which class is owed is a choice of class, not of lever." Is the argument for the shorter span sound (which extent is the verdict USED over); build the short partial overlap within the band and say what the pair is given today and what consumes it; is that a wrong answer, a refusal owed, or a taste.
G6. **The merge.** Four conflicts: `trace.rs` (main's new `circle_frame` kept, the lane's arc reach kept in `circle_crossings_to`, `circle_crossings` dropped with main's `circle_frame` call in it); `replace_face.rs` (main renamed `spline_corner_root` to `corner_of_root` and dropped its spline argument: taken, with the lane's `corner_arm(inc.span)` lever); a test file where a hunk boundary cut a row's tail, "repaired"; the conic-centre pins (main's taken, regenerated, `trace.rs` 1 to 0, census clean at 199 reads). For each: is the merged code what both sides meant; did main's side of `trace.rs` or `replace_face.rs` bring a read that the unit's class covers and the merge left unconverted (sweep by value, not by name); is the repaired row whole and red on its mutant.
G7. **"Moves are the new rows only"** (the differential: the base's `analytic_root` detached beside the head at every call; 17,389 `ci` tests at 1e-9 and 1e-12, 79,091 and 78,526 calls; 266,511 calls in the slow step-import and topo rows; `ray_crossings`: only the new row moved, Positive to an escalation). The instrument is off the branch. Re-take what you can your own way at the sites X2, X3, X4 and X6 changed, on the f64 lane and on `Interval` where a suite reaches it, and say which sites no suite reaches on which lane.
G8. **X7, X9, X10 and the rows:** the iso row's doc ("pins the arm, not the lean"; "no door body reads the lean between its thresholds, and no suite builds a spline-wall ring at Interval": true?); `span_reach_bounds` as a registered `cover-kind-match` door with three readers (is the registration a hand-written census in place of the one you flagged, or the gate's own); `arc_cover`'s "one place" sentence; the filed row `reach-lever-from-reads-no-pivot-for-a-measured-or-face-reach` (P2) against what you found; BAND's row.
G9. **What ran, and what did not.** By the lane on the final tree: fmt; the clippy block with the census; `run-gates.sh` (70 OK); ruff; `work.py lint`; the doc gate; the `ci` profile of geom-brep, topo, step-import, sweep and editor-core (13,649 tests; all pass at the default ε and 1e-6; one red at 1e-12, sweep's prism-corner row, main's); the recourse rosters (16 tests, 14 pass; the two reds claimed main's: `edge_join_far_a_turn_on`, and `shell_witness`'s `test_tally`, filed by the lane on GREEN); `cargo test -p mesh --features budget` in release, 575 of 576 with the last row STOPPED at 840 s (`a_loops_edges_read_simple_knots`, said to be main's slow row), and the debug run stopped at the lane's own 50-minute timeout. Confirm each red on the merge base or on `origin/main`; say whether mesh's stopped row is a pass, a main red or unknown, by running it on the base; and run what the change filter selects for this diff that the lane did not (`scripts/ci-filter.py`), the python suite included if selected.

Verdict on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT; findings MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION with `sure` / `likely` / `unsure`; a short `## Style` section naming the questions exercised; the three ratings 1 to 5 with a line of evidence each, for the unit as it now stands; what you EXECUTED and what you ONLY READ, and for every count what it is judged against. Commit the report as `analysis/oneround/reach-from-the-read-point/delta-report.md` on your branch, push, and send the orchestrator its text (the verdict, every MAJOR and MINOR in full, the rest in brief, with the commit sha). Then stop.

---

# Section A: the rulings on your review (X1 to X10)

- **X1 (taken, demonstrated):** the trace conversion is observable and the unit's argument for having no row was false: your probe (a ray tilted 7.5e-9 off a plane, crossing at the middle of a run of 2: the old arm claims Leave where the run lies within the band over its whole length; the new code refuses) becomes the row; the arc's and the circle's arms get theirs.
- **X2 (taken):** the sibling in the same file, `trace::ray_crossings` (read by editor-core's trace marks), keeps the too-long arm and is converted too.
- **X3, X4 (taken, the one read point that is not the datum's):** the public `root_along` reads its reach off the file's carrier where the sine is evaluated on the chosen one; and its Newton loop serves any `Err`, a poisoned cover included, as a decided graze. Poison is never served as a decision.
- **X5 (possibly Ev's, asked before the final push):** a line against a plane whose file edge is not exact can now straddle and escalate where the base served a graze, so "no import admission moved" held of the corpus only. The lane says what the importer does on that escalation and builds one such edge; a valid file refused on the head comes to the orchestrator first.
- **X6 (taken):** the graze's read point is unpinned (every row seeds at the root); the root's final check is dead under convergence or unpinned.
- **X7 (taken):** the iso row pins a length and not the lean.
- **X8 (taken):** `parallel_reading`'s definite sign is levered at a bound from above on what it is used over; left unconverted on an argument, with no row.
- **X9 (taken):** a hand-written census of readers in place of a registered one; three docs false.
- **X10 (filed by the lane):** `Reach::lever_from` ignores its pivot for two variants.

---

# Section B: the implementer's report of the pass

reach-from-the-read-point: fix pass done on PR 7661. Head 3d6aa98822625a79a92f8e16cd2520b727895c66.

STATE AFTER THE STOP: same worktree, clean, nothing lost. Origin had b484c506e, which already held most of X1–X10. The probe scripts and logs survived off-tree.

MERGE: main at 812374b83a (441 first-parent commits). Four conflicts, all resolved:
- trace.rs: kept main's new circle_frame; kept my arc reach in circle_crossings_to; dropped circle_crossings, which carried main's circle_frame call too.
- replace_face.rs: main renamed spline_corner_root → corner_of_root and dropped its spline arg. Taken, with my corner_arm(inc.span) lane lever.
- a_trace_reads_a_piece_against_its_carrier.rs: both sides' tests kept. One hunk boundary cut my arc row's tail; repaired.
- conic-centre-reads.counts: main's taken, then regenerated with --write. trace.rs 1→0 (main's pin was circle_crossings' circle cover). Census clean, 199 reads.

X1: struck the "unobservable" argument. Rows:
- ray: the reviewer's probe, at both doors. Red on M4a, M4b and M4e.
- arc: a radius-10 circle tilted 1.2e-9; its quarter-turn arc reads definite. Red on M4c (the old ball radius).
- circle_crossings deleted (tests only); its 4 test readers call circle_crossings_to with taken=None. M4d has no site.

X2: ray_crossings converted (reach from the crossing, from below). lever-sources pin 2→1, cover reader registered, added to the class row. Its row is the ray row. Editor-core's trace marks reach it in no ci test, so that consumer is unpinned.

X3: the reviewer's two probes are rows via root_along. New row an_iterates_graze_is_read_from_the_iterate (a unit circle vs z=0.2, iterate beside the top). M2g is red on both circle rows; M2k is red on the line row.

X4: build_vertices hands root_along the file edge as a span of the CHOSEN carrier (span_on: the feet of the printed ends, the arc holding the middle's foot). It falls back to the printed edge only where the feet don't resolve.
- Row: step-import build::tests::a_vertex_root_is_levered_on_the_carrier_its_sine_is_read_on. Chosen line → graze; printed bulged spline → in band.
- Poison: a non-finite reach now escalates; it is never served as a graze.
- Moved: no corpus call (below).

X5: on an escalation, rooted keeps the first escalation and goes on through the vertex's other edges and faces. If none roots, build_vertices refuses the file (escalated_at, naming the vertex). A decided graze → Unfixed → singular_point.
- After X4 and X6 the reviewer's straddle case cannot occur: the chosen line is exact, and the Newton reads one bound.
- The built edge is X4's row. The base levered at the printed spline's D=2 and read 1.6e-9 in band, so the base REFUSED there; the head serves the graze.
- The head can still refuse what the base admitted in two ways: (a) an uncoverable chosen span (poison, which had no base path); (b) the line closed form exactly at a threshold. In (b) the levers differ by ≤ ~2× the file tolerance over the edge length, and where the head's is shorter, the base's D was not a bound from below on the reach.
- Measured, chosen span vs printed region per root_on call, no move: 22 798 calls at 1e-9 and 22 699 at 1e-12 (ci, 170 tests), 86 658 in the slow step-import set incl. the tier_gate corpus.
- No valid file the base imported was found refused on the head, so nothing is sent to you or Ev.

X6: the Newton reads each point it stands at once, root included: one helper, from below, non-Positive → graze. The separate final check is gone, so M2i/M2j have no site (planted as a second rule, M2i survives because that rule isn't in the tree). The doc is fixed; the straddle name is gone; the ellipse row is renamed and red on M2c.

X7: the iso row's doc says it pins the arm, not the lean. No door body reads the lean between its thresholds, and no suite builds a spline-wall ring at Interval. 338 slow lean reads, none moved.

X8: not converted; the site doc says why.
- The definite sign is acted on (it sends the pair to crossing_reading, never to the overlap reader). Its question is over both spans.
- An overlap-length arm would read every square crossing parallel (their projections overlap over a point).
- Row the_parallel_screens_definite_sign_reads_the_shorter_span: a 0.05 tail overlap and a square crossing.
- DESIGN NOTE for you, not picked: on a short partial overlap within the band, the pair gets a crossing (a point), not an overlap record. Which class is owed is a choice of class, not of lever.

X9:
- Body states what flows where (root_along takes a view of the carrier it solves on; Incident holds the span).
- Topo now reads only its own door (piece_reach_bounds), so arc_cover's "one place" sentence is true again.
- span_reach_bounds is a registered cover-kind-match door (EXTRA_DOORS), with its 3 readers registered and the router's line restored.
- edge_extent_inf's doc names the left callers and their rows; offset_corner_arms_for_tests' doc is fixed.

X10: filed work/oneround/reach-lever-from-reads-no-pivot-for-a-measured-or-face-reach.md (P2), listing the builders and the pivoting readers. Band's row now gives cap_transverse's bounds: Zero/circle from above, definite/ellipse from below.

MUTANTS re-planted:
- red: M2g, M2k, M2c, M4c, M4e;
- red on verdicts or values: M5a, M5b, M5c;
- no site: M2i/M2j, M4d.

DIFFERENTIAL (probe off-branch; base analytic_root detached beside the head at every call):
- ci workspace: 17 389 tests at 1e-9 and 1e-12, 79 091 and 78 526 calls.
- slow step-import plus topo rows: 266 511 calls.
- Moves are the new rows only.
- ray_crossings: only the new row moved (Positive→esc).

RAN (final tree):
- fmt, the clippy block with the census, run-gates (70 OK), ruff 0.16.1 (133 OK), work.py lint, doc-gate: all clean.
- ci profile of geom-brep, topo, step-import, sweep, editor-core, 13 649 tests: default and 1e-6 all pass; 1e-12 13 648 (main's prism-corner row).
- Recourse rosters, 16 tests: 14 pass. The 2 reds are main's: edge_join_far_a_turn_on (orbit row) and shell_witness test_tally (no row, filed: work/green/main-red-predicate-name-coverage-reads-shell-witness-test-tally.md). No new decided name in the diff.
- mesh --features budget, release: 575/576 pass, 0 fail. The last row was stopped at 840 s: a_loops_edges_read_simple_knots, main's slow row (two open rows). Debug cargo test: 254 lib pass; tests/all stopped at my 50-minute timeout on those slow rows.
- No hosted run was read.
- No helper used in this pass.
