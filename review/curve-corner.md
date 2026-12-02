# Review B: PR 8028 `embedcorner/curve-corner` at frozen head `8fd9ded998`

**Verdict: APPROVE-WITH-FIXES.** I found no unsound presentation. A
randomized probe checked about 3,000 corner presentations of two curves
against a point-in-face oracle and found no violation at the head.
But the suite cannot fail when two of `curve_onward`'s three guards are
dropped, and the probe shows both of those guards are load-bearing.
This is the same kind of gap as PR 7320's: a hole no row could catch.
One fix is owed: a row that goes red under each of those two mutants.

## What I executed

- A release build of `topo --lib` at the head (worktree off
  `origin/embedcorner/curve-corner`), plus the PR's named rows:
  the three `a_curved_next_edge*` rows, `two_arcs_of_one_circle_are_read_on_through_their_vertex`
  and `an_arc_of_one_circle_that_does_not_continue_the_shared_arc_is_not_read`.
  All green.
- **Mutants**, each switched by an environment variable so one build
  serves them all. They are in `curve_onward`, `graph_read` and `reading`
  (commit on this branch, never to merge). Each was run against the whole
  `injective::` suite (258 rows) and against the probe:

  | mutant | `injective::` suite | probe |
  |---|---|---|
  | `MUT_NOAPART`: the `apart(.., &on.others, ..)` guard dropped (the PR's mutant) | **red**: `a_curved_next_edge_that_comes_back_into_r`, `Of((0.66, 1.04), (-0.18, 0.1))` | 6 bad of 1051 |
  | `MUT_NOMONO`: no advance test on any piece | **all green** | **112 bad** of 1625: three boundary crossings in one column of R |
  | `MUT_FIRSTONLY`: advance tested on piece 0 only | all green | 0 bad |
  | `MUT_NOPAST`: the "passes the far end" test dropped | **all green** | 0 bad, same presentations |
  | `MUT_SHORTREACH`: reach taken over the vertex piece only, not up to the far end | **all green** | **324 bad** of 1900: a column of R the run does not cross |
  | `MUT_NOLIESBACK`: `lies_back` dropped | red: `an_arc_of_one_circle_that_does_not_continue…` | n/a |

- **The probe** is `review_probe_corners_of_two_curves` in
  `presentation_rows`, on this branch. Each case builds a random plane
  face from three edges:
  - E, the upper half of a circle of radius 0.5, 0.75, 1 or 2 through
    `(1, 0)`;
  - O, from `(1, 0)`, a circle or an **ellipse** with semi-axes in
    [0.05, 2], `u_ref` one of 12 exact unit directions (so both tangent
    and non-tangent corners occur), turning either way, over a sweep of
    0.2–6.2 rad (arcs that **nearly close** included);
  - a line back to E's far end.

  Loops that are not simple are skipped. For each face, 6 random cells
  about the vertex are presented from both shared indices with
  `present_plane`. For every `Of(Zero::Curve)` the oracle samples 60
  columns of the final R and requires exactly **one** boundary crossing
  per column. It also samples points on each column and checks the face
  side the presentation names, using a winding number on a dense
  polyline. Over seeds A and B (800 and 1,500 faces; 913 valid; 2,937
  presentations, every one a run), the head shows **0 violations**.
  The oracle is sensitive: it flags `NOAPART`, `NOMONO` and `SHORTREACH`.
- I checked CI run 46907032345 by API: `head_sha` = `8fd9ded998…`. The
  following jobs are green: `test (kernel)`, `test (app)` and
  `corrupt input`. `lint` is red, and the log shows the only gate that
  failed is `scripts/gates/bit-identity-consumer.sh`. The slow-set
  "matches no test" errors in that log are the selftest's fixtures. The
  mesh-budget job is still running and does not gate.

## Claims

1. **Sound: HOLDS.** By inspection:
   - `runs` cuts O over its whole span with closed `meets_range`, so
     every parameter of O in the columns is in some run.
   - The vertex run is decided monotone on each whole piece. A piece
     that turns inside its own enclosure therefore refuses
     (`MUT_NOMONO` shows the alternative).
   - The other runs are held `apart` from the final `(x, y)`, after
     `clear` has grown it.
   - `reach` spans `tv..out` in 8 sliced enclosures, and monotonicity
     makes the points past `out` lie past `a1`.

   I tried each of the brief's attack shapes; none broke it:
   - O coming back tangent to a column line or at a column end: closed
     `meets_range` makes it a run, and `apart` takes the full piece
     hulls.
   - A vertex run leaving across the other axis: R grows to hold it.
   - Ellipses, and arcs that nearly close.

   None of these gave a violation in about 3,000 presentations. One
   limit: plane charts only, with E fixed as a half circle.
2. **`away_product`: HOLDS** (by inspection of the diff).
   - `continues` reads the same as before: the arc-`None` path still
     returns false through `?`, and the sign test is unchanged.
   - `lies_back` is `one_conic` ∧ a positive away product. Its only row
     goes red without it.
   - A *different* conic lying back (a cusp) is not covered by
     `lies_back`. It reaches `curve_onward`, where piece 0 runs back
     across the columns and is typed `Structural`, per axis. That is
     sound.
3. **Scope guards: HOLDS.**
   - `reading` gates on `periodic_axes == [false; 2]`, and
     `a_curved_next_edge_on_a_periodic_chart_is_not_read` pins
     `Structural(Vertices([v]))`.
   - `corner_of` returns `None` for a closed edge
     (`injective.rs:5932`, head numbering). The only other `Corner`
     (`run: true`, `:6085`) is derived from one `corner_of` made, so
     `graph_run`'s new closed-edge return is unreachable defence. It
     loses nothing.
4. **Acceptance: FALSIFIED in part.** The rows reproduce green, and the
   PR's mutant goes red for the stated reason (above). But the brief
   requires that dropping the monotone-advance test, or the far-end
   test, goes red somewhere. **Both survive the suite.** See MAJOR-1
   and MINOR-1.
5. **Nothing certifies that should not: HOLDS**, on CI's negatives and
   on the lane's measurement. My probe adds 2,937 presentations with no
   false one. Caveat (NOTE-1): the census and tour "after" numbers are
   from `2b4656ba1e` on base `bc0b84677f`, not from the frozen head.
6. **The barrel's `Interval` exit: HOLDS.** The `three-fillet…` row
   already listed the barrel as cylinder × cylinder at its walls' seam
   (`3v1 × 4v1`, `14v1`) on main `0c1eb97ad`, which was measured with
   the removed ladder. Both walls are cylinders, which `reading`'s
   periodic gate keeps out of this reading.
7. **The rows: HOLDS.** `a_four_arc_barrel_is_embedded_at_its_tangent_joints_in_every_pose`
   asks the five poses at both scalars, or pins its exit by name, and
   is added to the slow set in `.config/nextest.toml`. I did not time
   the 84 s.
8. **CI: HOLDS** (above).

## Findings

**MAJOR-1 (DEMONSTRATED): `curve_onward`'s monotone-advance test and
its reach are load-bearing and pinned by no row.**
- Dropping the advance test leaves all 258 `injective::` rows green.
  The probe then finds 112 presentations with three boundary crossings
  in one column of R. The face alternates across each crossing, so the
  named side is wrong there.
- Taking the reach over the vertex piece only also leaves the suite
  green. The probe then finds 324 presentations with columns of R that
  the run does not cross.

This is the brief's own warning case. A future edit could drop either
guard and stay green.

Fixtures from the probe. E is the unit circle (`re 1`) unless noted;
O's centre is `(1, 0) − a·u_ref`, `cw` axis −z; shared index 0:
- **NOMONO:** `re 0.75`, O an ellipse with `a 0.26207`, `b 0.21896`,
  `u_ref (−0.6, 0.8)`, sweep 5.0329, cell
  `(0.98190, 1.01227) × (−0.15999, 0.39983)`.
- **NOMONO:** `re 2`, `a 0.11515`, `b 0.06688`, `u_ref (−0.8, 0.6)`,
  sweep 3.6557, cell `(0.99698, 1.07559) × (−0.07535, 0.05163)`.
- **SHORTREACH:** `re 1`, `a 0.42956`, `b 0.21800`, `u_ref (0.8, 0.6)`,
  sweep 5.5728, cell `(0.99625, 1.00306) × (−0.08385, 0.00566)`.

The full lists are in this branch's `review/probe-*.out`.

**MINOR-1 (BY-INSPECTION, with the mutant run): the "passes the far
end" test is not load-bearing.**
- `MUT_NOPAST` changes no presentation in the probe and no row in the
  suite.
- The likely reason is the same as `monotone_run`'s own doc
  (`:7896`). A vertex run that stops inside the columns stops at O's
  far vertex, which is then in R and not an end of E, so `alone`
  refuses first.
- `monotone_run` says this at the claim site; `curve_onward` does not.
  The PR body lists the test among its soundness steps.
- Either a row that reaches it, or a "not load-bearing, defence"
  sentence at the claim site.

**MINOR-2: `MUT_FIRSTONLY` also survives the suite and the probe.**
That is expected on conic charts: one turn of `c + A cos(t + φ)` inside
the columns cannot be followed by a pass past `a1`. That is the same
argument `monotone_run` writes out (`:7836`). It is not written at
`curve_onward`.

**NOTE-1: the census and tour "after" were measured off the frozen
head.**
- `measure/curve-corner.md` measured `2b4656ba1e` merged onto base
  `bc0b84677f`.
- The head merges base `2c713e9227`, which changes
  `Presented::ball`, `Surface::eval`/`jet`'s plane `v_ref` and
  `clearance::extent_of`.
- The head also adds the two test-only commits.
- The barrel rows and the compound corner ride green on CI at the head,
  but the 42-test table and the tour lines are not re-taken there.

**NOTE-2:** `share: 1.0` in a curved `Onward` is a placeholder.
`share` is read only on the `corner.run` path, where O is a plane line.
It means nothing for a curve.

## Style

Questions exercised: Q1 (prose and constants grep over `curve_onward`,
`graph_read`, `monotone_run`, `narrowed`), Q3 (via mutants), Q4 (grep of
"straight in the chart" / "only beside" across `injective.rs`), Q5
(module header `:44–48`), Q6, Q7. **Q8 not done**: I read
`injective.rs` about lines 5300–8010 and 9690–9880, not the whole
27k-line file.

- `injective.rs:6682–6804` vs `:7814–7955`. **sure.** The unit asked
  for O "read by the code that reads the first", "not a second, shorter
  ladder". `curve_onward` re-implements that code beside it:
  - its own advance-sign closure (`:6742`, cf. `monotone_run`'s
    `:7821`);
  - its own halving to the far end (`:6771`, cf. `narrowed`'s `:7939`);
  - a second `const REACH: u32 = 8` with the same slice hull
    (`:6778`, cf. `:7602`);
  - a third copy of the per-run other-axis hull (`:6789`, cf.
    `graph_read`'s `reaches`).

  Only `runs` and `apart` are shared. This is the "almost parallel"
  shape: the `others` hull already differs from `graph_read`'s (no
  `nearest` wrapping), which is right only while the chart has no
  periodic axis.
- `injective.rs:6701`. **likely.** The periodic refusal in
  `curve_onward` is unreachable behind `reading`'s gate (`:6153`). It is
  two spellings of one scope rule, and the pinned row cannot tell which
  one holds.
- `injective.rs:9816`. **likely.** `graph_run`'s closed-edge return is
  dead by `corner_of` (`:5932`). The comment says why, but nothing
  makes it fail-loud if `corner_of` changes.
- `injective.rs:6750`. **unsure.** `Structural` is typed when piece 0
  is decided the wrong way on this column axis. That is right per
  axis, and `present_curved` meets the two axes. But a corner whose O
  runs back on both axes is typed unread "at any depth" on one piece's
  sign. I did not try to find a reading that a smaller cell's E-run
  would change.
- `injective.rs:44–48` (module doc). **unsure.** "Where the other is
  decided to leave onto its face side; where it is not … one run"
  still reads as written for a straight other edge only. A curved O has
  no `leaving` reading at all. Not stale, but it does not say so.
- Class note (Q3): every guard of `curve_onward` except `apart` has no
  red row. I would sweep `line_onward` and `leaves_line` for the same
  shape with the same mutant approach.
- The PR body's §5 sweep is blind to readings that admit an edge
  without `alone`/`only`/`reach_holds_only`. It names that blind spot
  and runs a second pass over the direct readers of
  `piece.local.edges`, which I accept. **likely** fine.
