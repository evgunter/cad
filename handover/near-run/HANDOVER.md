# Hand-over: `embed/near-run` to the lane that builds the bracket search

Scratch for the hand-over. The receiving lane's first commit removes
`handover/near-run/`. Written 2026-12-06 by the lane that built the unit
to `c96eff0be2`. The reader is assumed to have this branch and nothing
else: no container, no scratch, no chat.

Line numbers are of the tree at `c96eff0be2`.

## 1. What is on the branch, what stays, what the ruled build replaces

The unit: `work/embed/the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs.md`
(ruling: `docs/DESIGN.md` `[topology.tiers]`, PR 7673). The branch is
main at `2247d94daf` plus the unit.

**Stays** (ruled, measured, or untouched by the new design):
- The rate: `injective::Opening` (`crates/topo/src/injective.rs:1442`),
  `Opening::sine`, `parts` (`:1540`) taking an `Opening`. `Off` is the
  carrier arm, `Between` a plane between the faces.
- `tied_parted` (`:1796`) reading `Opening::Between(x.sine, y.sine)`
  (orchestrator's ruling, 5 Dec). Its lever is the tie's arm, untouched.
  EMBEDCORNER's `[ev]` PR 8191 would remove `tied_parted`; whichever
  lands second drops the call.
- Which parts are strangers, by key: `wedge_reach::Keyed::strangers`,
  `Keyed::near_from_edge` (`crates/topo/src/wedge_reach.rs:270`),
  `Beside`. "What the pair shares" is every edge and vertex on both
  faces.
- The per-kind closed forms the low end reads today, in
  `crates/geom-brep/src/extent.rs`: `Chord::off_line` (`:2125`),
  `Chord::below_circle` (`:2153`), `Chord::below_point`,
  `Chord::of_circle` (closed-form sagitta), and the whole-circle
  readings inside `Strangers::near_from_edge` (`:2345`, the `about`
  closure at `:2349`).
- The unit's rows: `extent::tests::the_near_run_*`,
  `a_thin_strips_near_run_is_certified_at_a_box_scalar`,
  `wedge_reach::rows::*`, `crates/topo/src/near_run_bodies/`, the
  turned-over `injective::margin_reach_rows`, the sector-sliver rows in
  `crates/topo/tests/contact9_side_codes.rs`, the tour's
  `the_spring_is_embedded_where_its_spline_strips_read_no_near_run`.
- The filed rows under `work/embed/` and `work/embedwalk/` (see the
  unit row's dated section).

**NOT on the branch, though ruled as taken:** the clamped foot
(`least_norm`) and the gauge forms. They are in the patch only (§4).

**Replaced by the ruled build** (Ev on `[ev]` PR 8367, 5 Dec: the
question measures the run itself, on its lane, as an enclosure refined
until each margin the run enters resolves; tier 3 keeps no run; every
fixed piece count goes):
- The fixed piece counts: `STRANGER_HALVINGS`, `ROUND_FROM_HALVINGS`,
  `CONIC_HALVINGS`, `SPLINE_HALVINGS` (`extent.rs:2231`–`2237`),
  `Chords::of`'s two cut lists, and with them the count's guard rows
  as guards (the tour's spring row stays as a body row).
- The near slots tier 3 keeps: `Run { near, far }` (`extent.rs:1887`)
  in `Tier3Facts::edge_runs` / `vertex_runs`
  (`crates/topo/src/rest_facts.rs:175`), `WedgeReach::runs_from_edge`
  returning `[Option<Run>; 2]` (`wedge_reach.rs:466`),
  `run_from_vertex` (`:433`), the per-edge `chords` cache
  (`edge_chords`, `:447`), and `injective::Facts::of`'s `crossed` /
  `Facts::run` (`injective.rs:618`, `:674`). Main's FAR-run slots,
  `keep_fan_runs` and the far side for a face with no stranger stay
  exactly as main has them: they are the second unit's
  (`work/embed/a-run-behind-a-verdict-is-a-bound-read-at-a-resolution-chosen-ahead-of-the-decision.md`,
  "What the build owes").

## 2. Measurements

All gate profile (the `test` job's env in `.github/workflows/ci.yml`:
opt-level 1, debug line-tables-only, strip debuginfo, LTO off,
`CARGO_INCREMENTAL=0`; add `CARGO_BUILD_JOBS=3` or the sweep test build
is killed for memory), ε 1e-9, each row alone. "main" is a clean
worktree at `2247d94daf`. "search" is the scratch prototype (§4) with
the clamped foot on.

**Why the head as pushed cannot land.** Rows of
`sweep::all self_intersection_proves_injectivity::`:

| row | main | head `c96eff0be2` |
|---|---|---|
| `a_rounded_cylinder_cut_clear_of_its_torus_is_embedded_in_every_pose` | PASS 5.2 s | FAIL 347 s, `Uncertified{Departure}` every pose |
| `a_hole_a_millimetre_from_a_fillet_strip_is_embedded_in_every_pose` | PASS 46.9 s | FAIL 94 s |
| `a_band_across_a_rods_seam_is_embedded_in_every_pose` | PASS 49.6 s | over 22 minutes, stopped |

Cause: the near run read exactly 0 on 39 of 1,280 kept slots, and a
lever of 0 parts at no angle. Every other of the 636 rows of the set
that had finished at 1e-9 passed; no tangent-pair or tied-vertex row
turned. 1e-6, 1e-12, the fast sets and the walk were NOT run on this
head.

**Fixed-count measurements** (clamped foot on; none lands):

| config | band | cylinder |
|---|---|---|
| foot only (conics 32) | over 600 s | FAIL 325 s; 10 kept runs under 1e-12 |
| gauge, conics 32 | not finished at 420 s | FAIL 201 s; 7 zero |
| gauge, conics 64 | PASS 52.5 s; smallest kept run 3.18e-4 | FAIL 194 s; 7 zero |
| chords alone, conics 64 | PASS 51.3 s; smallest 1.80e-4 | FAIL 322 s; 10 zero |
| gauge, conics 32, stranger circles 64 | not run | FAIL 186 s; 4 zero |

The hole passes on the clamped foot alone: 44 s, smallest kept run
1.000e-3 (the true gap), no zero.

**The search prototype** (start: a line whole, a curve in four; stop at
low ≥ high/2 or the cap; run at tier 3's slot, which is NOT the ruled
caller):

| row | search, cap 64, no prune |
|---|---|
| cylinder | f64: all five poses hold; `Interval`: all five refuse (trap 1). 125 s. Brackets: low 6.95e-5 / high 1.084e-4 in 10 cuts; low 8.95e-5 / high 1.084e-4 in 11 to 15 cuts |
| band (width 0.002) | FAIL, `Budget{Pairs}` faces 6\|8; one slot low 0 / high 2.279e-3 at 64 cuts (trap 3) |
| hole | PASS 47 s; low 8.80e-4 / high 1.749e-3 in 20 cuts |
| 472 unit rows (`near_run_bodies::`, `extent::tests::`, `wedge_reach`, `injective::`, `rest_facts::`) | 466 pass. Fail: `the_near_run_is_from_below_and_within_its_stated_under_read` (hexagon reads 0.866 of 1) and `what_two_faces_share_is_every_cell_on_both`, both because a factor-of-two stop is looser than their slack; the two `the_controls_are_embedded_whole` (main's regression, below); `a_cone_face_in_the_band_…` at both scalars (trap 2) |
| the suite file's fast set (`--profile ci`) | 48 of 48, 1.5 s summed |
| Sym walk `mass_props_are_thread_count_invariant::the_walk_matches_the_serial_walk_at_one_and_four_threads` | 67.3 s (main's earlier tree 74.0 s; fixed counts 109.6 s) |

Cuts at cap 64: unit set 1,323 slots cut, 25,290 cuts, 52 at the cap;
suite fast set 120 slots, 2,952 cuts, 24 at the cap.

**The band with the prune** (drop a pair whose low end is past the
bracket's high end):

| cap | verdict | seconds |
|---|---|---|
| 64 | FAIL | over 420 |
| 512 | PASS | 53 |
| 4096 | PASS | 49 |

Its two brackets: low 1.271e-3 / high 2.279e-3 in 122 cuts, 65 pairs
alive, 268 pair readings; low 3.18e-4 / high 5.70e-4 in 278 cuts, 129
pairs alive, 580 readings.

**The revolved notch's control** (`near_run_bodies::…::a_cone_face_in_the_band_beyond_its_first_end_is_never_certified_by_its_pair`,
the control inside it, S against P): concentric rims. Fixed counts read
5.0000e-5; the search read 0 at 64 cuts; the truth is 5.0e-5.

**Not run under the search:** the tour's spring; the slow set; 1e-6 and
1e-12; the walk.

**Main's own regression.** `near_run_bodies::at_f64::rows::the_controls_are_embedded_whole`
fails on main at `2247d94daf` with no unit (my rows copied onto it):
the revolved notch, `Refused(Uncertified { a: 1v1, b: 2v1, shared:
Edge(3v1), arm: Departure })` in 0.26 s. It held on `a60dc87b17`.
Another lane bisects it; the row is excepted BY NAME from acceptance
while that is open.

**Cost attribution of the fixed-count near run** (before main's merge;
topo + sweep fast sets, seconds summed over calls): reads 20.0 s
(circle→circle 6.33, line→line 5.31, spline→spline 3.81, circle→line
2.03, ellipse pairs 1.79); building pieces 3.3 s. The fast sets were
344 s against a base of 270 s; the probe accounted for about 26 s of
the 74.

## 3. Three traps

1. **A `Trv` made at a box scalar drops the run.**
   `injective::Facts::of`, the `lever` closure (`injective.rs:618`):
   `run.length().is_certified().then_some(run)`. On the cylinder at
   `Interval` four kept runs of about 1.0 arrived as
   `[0.99999999999964, 1.00000000000035]` decorated `Trv` and were
   dropped, so the pair had no lever and refused with every bracket
   positive. The `Trv` is made by a quotient whose divisor's enclosure
   touches zero before its floor: in the patch, `least_norm`'s
   `/ dd` and the gauge's `/ self.det`. Under the ruled design nothing
   is kept and lifted, but the two readings must still certify at a box
   scalar: a row each, of the shape of
   `a_thin_strips_near_run_is_certified_at_a_box_scalar` (a segment
   parallel to an axis).
2. **The closed forms must stay members of the low end's max.** A piece
   about a WHOLE circle (`Strangers::near_from_edge`'s `about` closure,
   `extent.rs:2349`, and the `(Some(circle), None)` arm below it) and
   the gauge about a whole ellipse. The prototype's `read` left the
   whole-circle form out for curved pairs, and two concentric rims
   5.0e-5 apart read 0 after 64 cuts where fixed counts read 5.0000e-5.
   Chords alone would need about L/√(g·r) pieces there: thousands at
   5e-5, hopeless at the in-band twin's 2e-7.
3. **Cuts scale as a strip's length over √(gap × radius).** The least
   low end is a minimum over every pair along a parallel strip, so it
   cannot rise until all of them are cut. The band (L ≈ 3, r ≈ 0.5):
   estimate 90 and 180 pieces a side at gaps 2.28e-3 and 5.7e-4;
   measured 122 and 278 cuts. At cap 64 the stuck pair still had both
   covers and bulges of 1.1e-2 on pieces 0.20 long. Without the prune
   the pair list grows with every cut.

## 4. What `search-prototype.patch` contains

A diff of a scratch worktree against `c96eff0be2`. Everything is behind
environment switches and is scratch: names start `nr_` / `Nr`, there
are no rows, and docs are notes.

`crates/geom-brep/src/extent.rs`:
- `NrGauge` with `of`, `coords`, `piece_below`: conic-run's `Gauge`
  arithmetic copied, plus `coords(p) -> (s, t, signed height)` and the
  piece form `d ≥ √(max(0, h_min − β)² + (m·max(0, G − β/m))²)`,
  `G = max(0, g_min − 1, 1 − g_max)`. **What lands is methods on
  conic-run's `Gauge`, not this twin.**
- `nr_gauge`, `nr_env`, `nr_foot`, `nr_refine`: switches
  (`CAD_NR_GAUGE`, `CAD_NR_CONIC`, `CAD_NR_CIRC`, `CAD_NR_FOOT`,
  `CAD_NR_REFINE`).
- `nr_positive`: positivity read off `Debug` text. A hack for the
  bisection; not to land.
- `least_norm(w0, w1)`: **the clamped foot.** Used in `off_line` and
  `below_circle` in place of the mean-direction projection (the two
  hunks that follow it). Ruled as taken.
- `NrStat`, `SEARCH`, `REFINED`: statistics. Dead code after the fix
  noted in §6; trace only.
- `Chord.span`, `Chords.carrier`, `Chords.all`: what a piece needs to
  be cut again.
- `Chords::make`, `coarse`, `on_curve`, `halves`: a piece over a span;
  the starting cut (a line whole, a curve in four); three points on the
  curve for the high end; a piece in two.
- `Chords::refined`: the bisection (A′). Diagnostic only; ruled out.
- In `near_from_edge`: the switch into `search`; the bisection call;
  the gauge as a max; `ZERO` / `ZTERMS` / `VZERO` traces (trace only).
- `Strangers::search`: **the bracket search.** Pairs of (shared piece,
  stranger piece or vertex); low = least pair reading, high = least
  distance between points on the curves; best-first cut of the longer
  piece of the pair holding the low end; the prune
  (`CAD_NR_PRUNE`); `STUCK` / `BRACKET` traces. Stop rule low ≥ high/2
  is the SET-ASIDE answer's; the ruled stop is each margin at the
  caller.

`crates/topo/src/injective.rs`: three traces only (`DROPPED` in
`Facts::of`'s `lever`, `RUN` in `Facts::run`, `PARTS` in `parts`).

## 5. Three answers given to the orchestrator

- **A vertex shared alone:** the same bracket serves it. The shared
  cell is a point; each pair is (the point, a stranger piece or
  vertex); low and high read the same way; the shared side is never
  cut.
- **Which locus the near side reads FROM (the edge's own span, or its
  whole carrier) is OPEN**, not ruled (orchestrator's correction, 6
  Dec; the design question is the row filed on `embed/spline-locus`:
  the lever's inequality is about the curve the two surfaces meet
  along, so the span is the permissive distance, and the whole carrier
  may refuse a valid body where the other face is not there). The
  receiving lane takes the FROM locus as an explicit argument. What the
  branch reads today is the span. I gave "the span" as my answer to the
  orchestrator; read that as an opinion. What was measured on the
  cylinder, and no more:
  - a line edge about 1 m long starts at (−0.41615, 0.99989, −0.90930)
    and a circle's arc ends at (−0.41615, 1.00000, −0.90930); they share
    no vertex, and the sampled distance between those two ends is
    1.08e-4;
  - with the line as the shared edge (read FROM its own span, one
    piece: the segment) and the arc as the stranger, two readings were
    zero: the segment about the stranger's WHOLE circle
    (`Chord::below_circle` with the clamped foot: the trace printed
    `whole=Some(0.0)`), and the segment against the arc's pieces (chord
    less a bulge of 3.0e-4 at 16 pieces);
  - `below_circle` reading zero is a bound being zero: the segment's
    least distance from the circle's axis is no more than the radius,
    its greatest no less, and its heights straddle the circle's plane.
    I did NOT check whether the segment meets the whole circle;
  - no reading of the shared line's WHOLE CARRIER was taken at any
    point: every measurement in this document reads the shared edge
    from its own span. So nothing here says what a whole-carrier FROM
    locus would read on this body.
- **The walk is serial.** Neither `clearance.rs` nor `injective.rs`
  uses a parallel iterator or a scope. Order-independence is still to
  be pinned: a pass is monotone under refinement.

## 6. Tried, and why it did not work

- **Fixed counts at any level.** 16 pieces to a spline refused a long
  helical sweep; 32 refused the tour's spring; conics at 32 refuse the
  band; no count tried holds the cylinder. A count is a resolution
  chosen ahead of the decision.
- **The gauge's piece form on the band.** It removes the bulge of the
  ellipse it reads whole; the OTHER arc's own bulge still has to fall
  under the gap. It decides only the stranger VERTEX beside an ellipse
  (reads 1.03e-4 at any count).
- **Bisection inside the reader (A′).** It is control flow on the
  body's scalar inside a `SpanLocate` reader on the path that
  certifies: the ratified-seam question. It also never refined vertex
  pairs. Ruled out; diagnostic only.
- **A bounds-comparison prune inside the reader** (for cost): same
  seam; withdrawn on 1 Dec.
- **A factor-of-two stop.** Looser than two closed-form rows' slack.
- **My statistics code** recursed in a destructor and crashed 500 rows
  in the first table; not the search.
- **The mean-direction projection** (`off_line`, `below_circle` as
  pushed): reads zero where a circle's centre is off the middle of a
  long segment. The clamped foot replaces it.

## The orchestrator's rulings for the build (EMBED orchestrator, 5–6 Dec)

- Home: `geom_brep::extent`, ONE type for the near side's bracket,
  built from the shared edge (curve, span) and the face's strangers
  (edges AND vertices), at the question's scalar. It gives `low`,
  `high` and one `step` (cut the pair holding the low end, longer piece
  in two; prune by the high end; says when nothing can be cut).
  Deterministic best-first from one initial state. The starting
  partition is a named structure constant: pin that the unit's bodies
  read the same verdict from a start of 2, 4 and 8.
- Caller: the question, where `extent_of` is read (`parts`,
  `curves_off`, the vertex reading if it takes the same run). It
  evaluates ITS OWN margins at the two ends: every margin passes at the
  low end: pass; fails at the high end: in the band, as today;
  otherwise `step` and ask again. The high end ALONE within the band:
  refuse at once, as that same decision's in-band arm (no new named
  decision), carrying the two parts and the length; justified
  geometrically (a part within the band of a cell of the other face),
  not as "no angle can pass". No sine, band or ratio enters the
  reader's signature. A face with no stranger has only a low end.
- Every reading the low end has today stays a member of its max; the
  search is for what they do not carry. NO new arc-against-arc closed
  forms.
- The cut constant: one named constant per pair of faces and shared
  cell, 4096, pinned; reaching it is a typed refusal, never a silent
  stop. The band's two brackets are pinned two-sided on their cut
  counts.
- The two readings (clamped foot, gauge) stay certified at a box
  scalar: a row each.
- Tier 3 keeps no NEAR run: the near slots this branch added come out.
  Main's far-run slots, `keep_fan_runs` and the far side for a face
  with no stranger stay as main has them (the second unit's).
- The point as shared cell: the type admits it with its own row; the
  caller for a vertex shared alone is wired in this unit only where
  the branch already reads a near run there.
- Taken: the clamped foot; the gauge's point and piece forms as methods
  on conic-run's `Gauge` with the `coords` helper (merge
  `origin/embed/conic-run` at its head, again when it moves,
  `origin/main` once it lands); `Opening::Between` and the rest as
  pushed. No fixed piece count for the near side anywhere.
- Pins: the rounded cylinder, the band, the hole, in every pose main
  runs them; a strip swept toward the band on a spline edge and on a
  conic edge; one row at 1.5 bands on a curved edge; the closed-form
  rows unchanged; a crossing body beside every arm that certifies.
  Mutants, each BUILT, red by name, tree diffed clean after: `step`
  that cuts nothing; the prune inverted; a margin's pass read at the
  HIGH end (red on an in-band strip AND on a crossing body); the early
  refusal off; the cut count unbounded.
- Acceptance: no main-certified body refuses on the head (ε 1e-9 whole
  sweep with the slow set, then 1e-6 and 1e-12, then the tour walk
  with the spring by name). `the_controls_are_embedded_whole` is
  excepted by name while main's regression is open.
- Cost: each added or edited row alone in the gate's profile; the Sym
  walk; cuts in total, the most on one pair, and how often the constant
  is reached, over the sweep and the tour.
- Coupled lanes: `embed/wedge-clears` (`injective::strip` reads
  `extent_of`); `embed/spline-locus` (the far side's whole carrier).
- Standing: no `Co-Authored-By` trailer and no model name in any
  commit, PR body, file or report; merge-only; the PR goes against
  `main`; one build or run at a time.

## Owed and not done

- Rows to file: EMBEDCORNER, whether a tied vertex's lever should stop
  where the face first ends (HELD until PR 8191 is ruled); the cost of
  the reading (P2), now moot under the search.
- Widen the title of
  `work/embed/a-curved-edge-that-is-no-circle-is-read-through-its-pieces-bulge-so-a-strip-narrower-than-it-has-no-near-run.md`
  (a short line against a circle's arc too) and add the three shapes
  measured on the cylinder (a stranger arc against a shared line, a
  stranger vertex against a shared ellipse, a stranger line against a
  shared circle's arc).
- No PR is open. No mutant was run on any head that will be reviewed.

## Appendix: the working state file, verbatim

# near-run STATE (written 2026-12-01 ~12:10Z)

Lane: implementer, branch `embed/near-run`, checkout /home/user/cad. Orchestrator: the orchestrator session (send_message). No Co-Authored-By, no model name anywhere. ONE build/run at a time. Launch long jobs `setsid nohup script &`, poll with `timeout … bash -c "until …"`.
Build env: CARGO_TARGET_DIR=/home/user/near-run-target CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 (tour: unset the PROFILE ones, `-j 3`, `--cargo-profile ci-tour`).

## Rulings in force
- Piece counts: line 1 FROM / 16 TO; circle arc 8 / 16 (closed-form sagitta); ellipse & spiric 32 each way (CONIC_HALVINGS=5); spline 64 each way (SPLINE_HALVINGS=6). Each with measured reason at its site in extent.rs.
- Tour row `projectbox::tests::the_spring_is_embedded_where_its_spline_strips_read_no_near_run` is the spline count's guard (Embedded AND no zero strip). Mutant "spline back to 32" must be red on it by name.
- Sym row (`sweep::all mass_props_are_thread_count_invariant::the_walk_matches_the_serial_walk_at_one_and_four_threads`, default profile, default ε): line 90 s; accepted over it if the split is spline pairs (say so in PR body); try 64×32 for splines only if over ~130 s. Nothing moves to the slow set for cost. BAND rows stay in the fast set; no line on work/band/log.md.
- No bounds-comparison prune (ruling 2 withdrawn). Do not optimise the far run.
- Spline-bulge row raised to P1 (work/embed/a-curved-edge-that-is-no-circle-…md); orchestrator moves it to work/embedsmooth at landing.
- Vertex-alone composed rate built; own heading in PR body; row filed (design).
- Carrier arm under-reads past a right angle: stays; row filed.
- Do NOT merge main (landing merged as PR 7983, main c0481a7a44; still do not merge).
- Do not run slow sets whole; run the suite file's slow rows etc. and say so.
- Report ≤150 lines by send_message after the chain+mutants on the MERGED tree; include walk wall time base & head and the spring's receipts on each.

## Heads
- c2286e8e25: original frozen base. Base measurements: fast set summed 345.0 s (m2/base-fast-1.log, 7274 rows); Sym 71 s; walk 397 s, 82/85 hold (m9/base-walk.out); spring Embedded cand 20 disc 4418 splits 4398.
- 7cbc5854e: all non-circle curves at 32 — REFUSED the spring (Budget Pairs, disc 41336 splits 65516; walk 721 s). Not the head reported.
- c2c48fe9c5 (+doc commits): spline 64 / conic 32. On it: set (386 rows) at 1e-9/1e-6/1e-12 = only base's reds (1e-9: notched rod, ring-and-interval-block mirrored; 1e-6: + curling sliver; 1e-12: + flat strip, crease, folded oblique cut); fast set 7277 pass, 323.2 s summed; editor 98/98; spring row PASS 120 s; walk identical to base's 87 lines, 422 s; Sym 114.4 s. ALL TO BE RE-TAKEN on the merged tree.
- NOW: merging origin/embed/verdict-read a60dc87b17 (cost lane). Conflicts in injective.rs, wedge_reach.rs, rest_facts.rs, validate.rs, certified_endpoint_census.rs, contact9_side_codes.rs, verdict-read's row file. It adds `WedgeReach::runs_from_edge(faces, ..)`, `EdgeLocus`, `BoundaryStations::run_from`, `span_pieced`, `RimPieces`; `spanned` takes `&RimPieces`.
- Need a NEW base worktree at a60dc87b17 (scratch `base/`, target /home/user/near-run-target-base) for base timings (fast set, Sym, walk) on the merged base.

## Mutants (mutants.py, results in mut/results.txt; pre-merge results are NOT evidence)
Pre-merge findings to fix BEFORE re-running:
1. M01 (sum back) red only on `a_wide_wedge_reads_one_under_the_plane_arm…` and `the_pairs_rate_is_the_sine_of_its_angle…`; NOT on a body row. Wall-foot row's doc claims red under the sum: trace (run M01 with hang 0.8/0.9/0.99; maybe only the carrier arm reads T|end0) and either add an obtuse-wedge body (2.6 rad, hang 0.6–0.8 band: sum reads ~1.9) or correct the doc. Orchestrator wants a body red under the sum.
2. M04 (bulge = cover's near distance) SURVIVED: add closed form to `the_near_run_is_from_below_and_within_its_stated_under_read`: ellipse (a=1,b=0.5) arc (-π/2, π/2) shared, stranger straight segment x = 1.05 from y=-1 to y=1: truth 0.05, slack ~5e-3 (check actual reading), chords alone read > truth.
3. M05 patch incomplete: must also disable `met.extend(vertices on both)` in `Keyed::near_from_edge` (wedge_reach.rs).
4. M02 red on wide-wedge, rate row and `two_walls_glued_across_a_circle_of_two_arcs_certify_beside_its_joint`; M03 red on eared strip, extent row and 6 body rows; M06 red on extent closed forms, wall-foot rows, controls. M07, M08 ran (results lost? see mut/results.txt lines). M09–M13 not run. M14 = SPLINE_HALVINGS 5 on the tour row (mutq.sh).
Patch strings must be re-checked against the merged source.

## Owed after the merge
- Resolve conflicts, build, fmt.
- Chain on merged tree: set at 3 ε; fast sets with per-row times vs merged base; editor rows ('clearance|m10_5|vessel_cavity|self_intersect'); tour spring row; whole walk (base a60dc87b17 and head, wall times, spring receipts); Sym time.
- Mutants once (after fixes 1–3), incl. M14.
- Gates on final head: cargo fmt --check; `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`; `(cd demos/tour && cargo fmt --check && cargo clippy --all-targets -- -D warnings)`; `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit`; conic-centre census --check (as ci.yml); endpoint census (`cargo nextest run -p geom-core --test all -E 'test(/^certified_endpoint_census::/)'`); `hand_written_impl_census`; rosters (`recourse_roster`); `GATE_BASE=<merged base sha> bash scripts/run-gates.sh`; slow-set names; `python3 scripts/work.py lint`; territory.
- PR against embed/verdict-read: body draft at ~/.local/share/cad-work/near-run/pr-body.md (placeholders @@MERGED@@ @@MEASURE@@ @@MUTANTS@@ @@SWEEP@@ @@RUNS@@ @@NOTRUN@@). `gh api -X POST repos/evgunter/cad/pulls -f title=… -f head=embed/near-run -f base=embed/verdict-read -F body=@file`. Do not merge it, no reviewers requested by me ("two reviewers" are the orchestrator's).
- PR body must also say: far run is the previous unit's and was the larger cost (callgrind on the fillet row pre-merge: far 56.8%, near 22.7%); run_from_edge called once per slot per tier-3 pass; walk times; Sym split; the spring refusal at 32 on an intermediate head.
- Final report ≤150 lines to orchestrator; then end turn.

## Update ~13:40Z
- Merged a60dc87b17 → head 97179cd938 (pushed). Conflicts resolved: `WedgeReach::runs_from_edge(faces, edge, carrier, span) -> [Option<Run>; 2]`; `edge_runs_beside_their_reference` compares kept.far(); fold_read fixture `rims(end, to, backward)`; census 219/106 (unverified until the endpoint census runs).
- Mutant fixes done: new closed form (line beside an ellipse's bulge) for M04; M05 patch completed; M01: measured that the wall-foot body is NOT red under the sum (threshold stays at 1 band; creased pair read under a carrier) → doc corrected, row filed `work/embed/no-body-row-holds-the-rate-under-a-plane-between-the-faces.md` (P2). Tell orchestrator in report.
- RUNNING: `final.sh` → logs in `f/` (state file `f/state`, ends ALL_DONE): mine A×3ε, fast, Sym, editor; base (worktree at a60dc87b17) A×3ε, fast, Sym; mine spring row, mine walk, base walk (f/walktimes); then mutq.sh (M01–M13 → mut/results.txt; M14 → mut/M14.log). Pre-merge mutant results in mut/results-premerge.txt (not evidence).
- After: gates (see list above; GATE_BASE=a60dc87b17…), fill pr-body.md placeholders, open PR, report.

## Update ~14:20Z (orchestrator's 13:48Z rulings)
- Head 53ad165224 (pushed). Sliver row now `…is_embedded_as_built`, pins ONE pose, cites the-verifier-reads-a-separation… row.
- Cost on merged trees (my opt-1/debug-0 profile): base a60dc87b17 fast 7358 rows 270.3 s summed, Sym 74.0 s; head 344.2 s, Sym 109.6 s (accepted as (i): spline pairs). Do NOT cut counts for cost; no (ii).
- Owed: (a) attribution table of the +74 s by curve kind (shared → stranger) and stage — probe patch lives ONLY in scratch worktree `mine/` (not for landing), run by probe.sh → f/near-cost.txt (lines "key calls pairs nanos", sum per key) and f/probe-fast.log; (b) answer: pieces are built once per edge per tier-3 pass (`WedgeReach::edge_chords` cache) and reused by every slot; possible value-preserving cut = cache symmetric curve–curve pair reads per unordered edge pair (only if the table says curve–curve dominates; take only if bit-identical, else ask); (c) gate-profile timings (gate.sh → f/gate-{mine,base}-{fast,alone1..3,sym}.log; env = ci.yml test job) — label every timing in PR body with its profile.
- If (b) finds nothing and ratio stays ~1.27: file P2 cost M row on EMBED's slate "the near run costs about a quarter of the fast sets' time in finishes of curved-edged bodies" with table (a).
- Sum-back mutant red on no body: accepted; PR body says why (composed rate is never larger than the sum, so the arm only refuses more; a check that only refuses may stand on unit rows).
- Queue: final.sh (walks, then mutq) → after.sh (gate.sh then probe.sh; ends f/afterstate AFTER_DONE). Mutants now build in the gate's profile.
- Then: gates, PR, report ("then the frozen head goes to its two reviewers").

## Update 2026-12-05 ~18:30Z — RESUMED after a 4-day stop (account usage limit)
Scratch, target dirs and worktrees survived. Branch head 53ad165224 = pushed. Nothing unpushed.
### What changed outside
- embed/verdict-read (+cost pass) and embed/stuck-typing MERGED to main 2 Dec (PRs 7666, 7974). My unit did not land. Main has moved ~3,300 commits; siblings changed injective.rs (shared reach preamble for the three corner presentations, tangent-pair reading, ChartCurve struct, short-other-edge reading, shared walls).
- Orchestrator's order now (5 Dec): (1) say what I have/lost; (2) MERGE origin/main (merge-only): pin/count files keep both sides and re-take by scripts; my row file ONE file with both sides' sections; wedge_reach.rs / injective.rs: resolve textual, STOP and send the hunk where it is a choice; say how the near run meets stuck-typing's `Stuck` loci / `stuck_together`, verdict-read's `RimPieces` / `runs_from_edge` as on main (through 730f40b396), the siblings' reach preamble; (3) chain once on merged head: build, fmt, gate clippy, conic-centre census --check, rustdoc step, run-gates.sh whole, endpoint census, doc tests of touched crates; `injective::` and the suite at three ε; fast sets of topo, sweep AND editor-core with reds and rows ≥1 s; tour spring row; whole walk vs MAIN's own walk; (4) cost vs main in the GATE profile (ci.yml test job env; CARGO_BUILD_JOBS=3 or the sweep test build OOMs): summed fast sets + six largest movers alone, labelled; attribution table; (5) mutants once on the reported head incl. spline→32 red on the tour row (M14); (6) report ≤150 lines; then two reviewers (orchestrator's).
### Rulings in force (unchanged)
splines 64 each way, ellipse/spiric 32; tour spring row is the count's guard; Sym row accepted at ~110 s (split = spline pairs: 114 s at spline-64/conic-32 vs 81 s at all-32, base 71–74); spline-bulge row P1; sum arm stands on unit rows (composed rate never larger than the sum, so it only refuses more), missing body filed; 20ε sliver row pins ONE pose, cites the wedge row; NO count cut for cost; no bounds-comparison prune; do not optimise the far run.
### Evidence in hand (all on pre-main-merge heads; must be re-taken after merging main)
- On 53ad165224's code (merge of a60dc87b17): set 425 rows: 1e-9 all green after the sliver row was turned over; 1e-6 red only `footballs_crossing_beside_an_apex_never_read_embedded`; 1e-12 red only `a_folded_oblique_cut_reads_violated_off_its_corners`, `a_metric_bound_reads_a_violation_past_a_refusal`, `a_split_cone_refuses_on_a_pair_holding_its_wall` — same as base a60dc87b17 by name. Fast sets topo+sweep (opt-1, debug 0): base 270.3 s / 7358 rows, head 344.2 s; no row ≥1 s. Sym 74.0 → 109.6 s. Editor 101/101. Tour spring row PASS 122 s. Walks identical 87 lines, 82/85 hold, base 654 s, head 644 s; spring Embedded cand 20 disc 4406 splits 4386 on both.
- Mutants on 53ad: only M01, M02 ran (mut/results-partial-53ad.txt). Pre-merge full-ish results in mut/results-premerge.txt (M04, M05 survived then → fixed: convex-side ellipse closed form; M05 patch completed).
- ATTRIBUTION TABLE (probe in scratch worktree `mine/`, gate profile, topo+sweep fast sets, f/near-cost.txt; seconds summed over calls): near:total 22.7 s over 884,826 slot reads; pair circle→circle 6.33 (111k calls, 14.2M piece pairs); line→line 5.31 (962k calls, 15.4M); spline→spline 3.81 (2,326 calls, 9.5M); circle→line 2.03; ellipse→line 0.65; ellipse→ellipse 0.63; ellipse→circle 0.51; rest <0.3 each; pair total 20.0. Build: spline 1.12 (1,227), line 0.73 (373k), ellipse 0.71 (3,684), circle 0.69 (80k), spiric 0.09; build total 3.3. far:read 2.83, far:locus 0.94. So the probe accounts ~26 s of the +74 s; the rest is NOT in the near run's own code as probed (candidates: rayon worker threads whose tables were not flushed (<2048 adds each), or the question's walk doing more work because levers are shorter) — unexplained, say so. Curve-against-curve non-circle reads are NOT the bulk (spline 3.8 + ellipse 0.6 of 20) → the once-per-unordered-pair cut is NOT taken.
- Gate-profile timings (c): NOT taken (gate.sh never ran).
### Files
pr-body.md (draft; placeholders; must be revised for main as base: PR now targets main? ASK/see orchestrator — base branch embed/verdict-read is merged), mutants.py (gate profile env, CARGO_BUILD_JOBS=3), mutq.sh, final.sh, gate.sh, probe.sh, walk scripts. Base worktree `base/` at a60dc87b17 → move to origin/main for comparisons.
- 5 Dec ~19:10Z: merged main 2247d94daf → df4f84b284 (pushed). Provisional choice in tied_parted: parts(Opening::Between(x.sine,y.sine)) — asked orchestrator; its doc still says 'summed' (fix once ruled). Census taken as main's (292/99) → re-take. PR goes against MAIN. chain1.sh running → g/ (mine & base(2247d94daf) A×3ε, fast sets topo+sweep+editor-core+geom-brep, gate profile); state g/state ends CHAIN1_DONE. Then: split the unexplained ~48 s (walk split counts vs seconds), tour row + walks vs main, gates, cost row (P2), mutants (M14 too), PR vs main, report.

## Update 5 Dec ~19:50Z — STANDING STOP FIRED on the main-merged head c96eff0be2 (pushed)
- tied_parted: orchestrator RULED `Opening::Between` (done, doc updated). Lever there stays the sibling's; file a row on EMBEDCORNER (P2): "whether a tied vertex's lever should stop where the face first ends" — NOT YET FILED.
- Valid bodies of main's suite refuse on the head (hold on main 2247d94daf): `a_rounded_cylinder_cut_clear_of_its_torus_is_embedded_in_every_pose` (main 5.2 s PASS; head FAIL 347 s, Uncertified Departure faces 1|4 edge 10), `a_hole_a_millimetre_from_a_fillet_strip_is_embedded_in_every_pose` (main 46.9 s PASS; head FAIL 94 s, faces 1|33 edge 69), `a_band_across_a_rods_seam_is_embedded_in_every_pose` (main 49.6 s; head >22 min, outcome unread); my control the revolved notch (faces 1|2 edge 3) also refuses. No tangent-pair/tied-vertex row turned. Other 630-odd rows at 1e-9 passed. 1e-6/1e-12/fast sets/walk NOT run on this head.
- CAUSE (traced): near run reads exactly 0 on 39 of 1,280 kept slots; `parts` then levered at 0 (716k Between sine 1.0; 387k Off 0.958; 236k Off 0.923). True near runs ~1.08e-4 (ellipse a short ruling away from the shared parallel) and 1e-3 (hole circle r=0.05 beside the shared line). Suspected mechanisms (from code, unconfirmed): (1) ellipse 32-piece bulge > 1e-4 and whole-cover reading about the shared circle too fat; (2) shared LINE (1 piece) about a stranger's whole circle via `Chord::below_circle`'s mean-direction projection reads 0 when the circle's centre is off the segment's middle; circle's 16 chords read gap − sagitta (9.6e-4 vs gap 1e-3).
- Sent to orchestrator with options: (A) two closed forms (line vs circle through clamped foot of perpendicular; tighter ellipse piece bulge) and re-measure the four rows on both trees — MY RECOMMENDATION; (B) a fallback for under-read strangers (needs design); (C) wait for a by-construction tight bound. WAITING FOR THE ORCHESTRATOR'S WORD. Nothing running.
- Observation for the report/row `a-pair-past-the-band-beside-a-shallow-wedge-refuses-on-its-budget`: a presented pair with kept run ≤ band can never part in any sub-cell; the walk could refuse at once (not built).
- Trace patch lives in scratch worktree `mine/` (CAD_PARTS_TRACE env: prints RUN near/far/raised in Facts::run and every parts() call). Base worktree `base/` at 2247d94daf, built in gate profile (target-base). Suspect-row script: sus.sh.
- 5 Dec ~20:15Z: orchestrator said GO for (A) as a MEASUREMENT in scratch only (mine/ worktree): CAD_NR_FOOT=1 = clamped-foot least_norm in off_line & below_circle; CAD_NR_REFINE=d = A' bisection of zero pairs (scratch positivity test via Debug text; a landed form needs a sanctioned value branch — raise it). meas.sh → h/ (times, *.runs, *.tail; state ends MEAS_DONE). Report ≤60 lines: per row per tree verdict, seconds, smallest kept near run, count of runs <1e-12 and why; class answer; signature needed from conic-run's gauge fn; spline row question (a-spline-shared-edge-is-read-from-its-own-arc… is it this defect?). Do NOT build before the orchestrator answers. Far run is never a fallback. New acceptance: no body main certifies refuses on head (1e-9 whole sweep; 1e-6/1e-12/walk before report).

## Update 5 Dec ~21:10Z — scratch measurement REPORTED; waiting for orchestrator's go/redirect
Scratch only (worktree `mine/`, switches CAD_NR_FOOT=1, CAD_NR_REFINE=<depth>, CAD_PARTS_TRACE=1 prints RUN and ZERO lines). Branch untouched at c96eff0be2.
- Clamped foot (`least_norm` in `off_line` and `below_circle`) alone brings the hole-beside-fillet plate back: PASS 44 s (main 46.9), smallest kept run 1.000e-3, no zeros.
- Rounded cylinder: FAIL at foot (325 s), depth 4 (246 s), depth 8 (253 s). At depth 8 no stranger EDGE reads non-positive yet it still refuses (faces 1|4, edge 10); kept runs at depth 8 NOT captured. Depth-0 zero pairs: line→circle (short ruling 1.08e-4 vs an arc whose whole circle passes through the ruling's foot; chord reading 0 at sampled mid distance 0.52 — UNEXPLAINED) and circle→line.
- Band across a rod's seam: zero pairs are ellipse→ellipse (bulge ~7e-4 vs sampled 5.7e-4: a ~1e-3 conic strip). No zero at depth 8 but row still >420 s (main 49.6 s); verdict unknown.
- Control (revolved notch): no zero run with foot; still refuses Uncertified Departure faces 1|2 edge 3 in 0.3 s — a different defect from main's departure changes; untraced.
- A' (bisection) problems raised: it branches on a value at the body's scalar (scratch uses a Debug-text hack) → ratified-seam question; cost on fast sets unmeasured.
- Gauge-bound signature sent for conic-run: `fn ellipse_gauge_below<T: SpanLocate>(e: &Ellipse<T>, a: Point3<T>, b: Point3<T>, bulge: T) -> T`.
- Proposed next (awaiting go): (a) traced cylinder run at depth 8 with every kept run, vertex readings, the short-ruling pair's off_line terms; (b) gauge bound in scratch for ellipse pairs on band + cylinder; (c) the control's departure trace vs pre-merge.
- Still owed after any build: EMBEDCORNER row (tied vertex lever), cost row P2, everything in the 5 Dec order (chain, cost in gate profile, mutants, PR vs main, report).
- 21:25Z: orchestrator GO on (a),(b),(c) scratch. RULED: clamped foot is TAKEN (lands with closed-form rows); A' NOT built (diagnostic only; design question goes to designers on my P1 row: widen its title (short line vs circle arc too) and add today's three shapes — TODO on branch); (b) use conic-run's Gauge (origin/embed/conic-run 0b0de13c23: geom_brep::extent::Gauge::of(&Curve3)->Option, distance_below(p)); piece form candidate: G = max(0, g_min-1, 1-g_max), d >= sqrt(max(0,h_min-β)^2 + (m*max(0,G-β/m))^2); measure band & cylinder: gauge at 32, at 64, chord-vs-chord at 64 (verdict, seconds, smallest kept run) and where the band's seconds go; (c) control's departure trace, name main's commit if shown. tied_parted: EMBEDCORNER has [ev] PR 8191 removing it — whoever lands second drops the call; tied-lever row HELD until 8191 ruled. Neighbour embed/wedge-clears (draft PR 8359) reads extent_of over my kept run. ac.sh running → h/c-control.txt, h/a-cyl8.txt, h/a-cyl0.txt. Report ≤60 lines; build nothing on branch.
- (c) DONE: main 2247d94daf alone refuses my revolved-notch control (same message, 0.26 s) → main's regression since a60dc87b17, not the unit's; commit not bisected. (a) DONE: cylinder zeros are all resolution: a 1.08e-4 edge joins a long line (A=(-0.416,0.99989,-0.909)) to a circle arc ending at B=(-0.416,1.0,-0.909) and to an ellipse; circle stranger chord bulge 3.0e-4 (16 pieces) > gap; stranger VERTEX B vs shared ellipse (32 pieces) reads 0 (vertices never bisected); at depth 8 remaining kept runs: 0 (vertex/ellipse, far 0.647), 2.35e-8, 3.3e-5, 1.08e-4. (b) RUNNING: b.sh → h/times3, h/b-<cfg>-<row>.txt (g32, g64, c64 on cylinder & band; g32circ64 on cylinder & control). Gauge copy = NrGauge in scratch with piece_below(a,b,bulge) and coords(p).

## Update 5 Dec ~23:40Z — measurements (a)(b)(c) REPORTED; waiting for the orchestrator's decision. Nothing running. Branch still c96eff0be2.
- (b) results (scratch, foot on, 420 s cap): band: gauge@32 unfinished (2 zero runs); gauge@64 PASS 52.5 s (smallest kept 3.18e-4); chords@64 PASS 51.3 s (1.80e-4). Cylinder: gauge@32 FAIL 201 s (7 zero); gauge@64 FAIL 194 s (7 zero); chords@64 FAIL 322 s (10 zero); gauge@32 + circle strangers@64 FAIL 186 s (4 zero, only "shared circle (8 pieces) vs stranger line" at Interval; new runs 8.95e-5, 1.03e-4).
- Gauge fixes the stranger-VERTEX-vs-ellipse zero (reads 1.03e-4). Needs helper coords(p)->(s,t,signed height) on conic-run's Gauge when landed (same module, no visibility change).
- My conclusion sent: foot lands; band needs conics at 64 (row would be the conic count's guard); cylinder cannot hold under fixed counts → needs closed forms for line/point vs circular ARC and arc vs arc (clamped angle), or the adaptive-resolution design answer; control needs main's regression found (row to file on whichever track — asked).
- Orchestrator rulings in force: foot TAKEN; A' NOT built; far run never a fallback; acceptance = no body main certifies refuses on head; build nothing until answered.

## Update 6 Dec ~00:10Z — orchestrator RULED after measurements; search prototype running in scratch
RULED: clamped foot taken (with rows). Gauge point form (stranger vertex vs ellipse) + piece form as max beside chords taken, as methods on conic-run's `Gauge` with my `coords` helper, in MY unit AFTER conic-run merges to main (merge origin/main then). NO arc closed forms. NO count-chasing: conics stay 32, circles as they are. The control is main's regression: a separate lane bisects; leave the row. THE UNIT CANNOT LAND ON FIXED COUNTS (the cylinder) → it WAITS on Ev's answer on [ev] PR 8367 (design: the question measures the run itself as a bracket refined until each margin resolves; later-unit home row work/embed/a-run-behind-a-verdict-is-a-bound-read-at-a-resolution-chosen-ahead-of-the-decision.md).
NEXT (scratch only, build nothing on branch): bracket-search prototype, measured. Mine: `Strangers::search` in scratch `mine/` (CAD_NR_SEARCH=<cap cuts per slot>, default 64 in search.sh; CAD_NR_FOOT=1; start: line whole, curve in 4; low = least pair reading (chords+gauge), high = least distance between points on the curves (ends+middles); best-first cut of the longer piece of the pair holding the low end; STOP RULE USED = low >= high/2 or cap — margin-independent, at the body's scalar in tier 3 through `SpanLocate::structure_bracket` (NOT wired at `parts`: say so); stats file via CAD_NR_STAT lines "searches cuts maxcuts caphits"; BRACKET trace lines for lows < 1e-2). search.sh → s/ (times, cyl/band/hole .txt/.stat, unit.log, suite.log, sym.log; state ends SEARCH_DONE). Still to do: tour spring row under the search (needs ci-tour build of mine/ worktree), main/head comparison columns (main: cyl 5.2, hole 46.9, band 49.6 s; head: FAIL 347, FAIL 94, >22 min). Report ≤60 lines: verdict, seconds, cuts total & max per pair, final low/high on pairs that mattered; suite fast set count/reds/summed s; Sym time; what breaks.

## Update 6 Dec ~02:30Z — search prototype REPORTED; waiting for the orchestrator. Nothing running. Branch still c96eff0be2.
Scratch search (CAD_NR_FOOT=1 CAD_NR_SEARCH=64; stop rule low>=high/2; at tier 3's slot via structure_bracket; NOT wired at parts; vertex-alone run left on fixed counts). Results:
- cylinder: f64 all poses hold, Interval all refuse (Uncertified Departure faces 8|11 edge 23), 125 s; brackets 6.95e-5/1.084e-4 (10 cuts), 8.95e-5/1.084e-4 (11–15 cuts). Interval refusal UNTRACED (suspect: low end not certifying at a box scalar → Facts::of drops the run).
- band (width 0.002): FAIL, >420 s, Budget(Pairs) faces 6|8; one slot low 0 / high 2.279e-3 at 64 cuts — UNTRACED (suspects: piece losing its cover when small; or thin parallel strip needs whole-strip refinement, cap must scale with length/width).
- hole: PASS 47 s; low 8.80e-4 / high 1.749e-3 in 20 cuts.
- unit set (472 rows): 466 pass; fails: closed-form hexagon row & rim-in-four-arcs row (factor-2 stop looser than their slack), two controls (main's regression), and `a_cone_face_in_the_band…` both scalars: the revolved notch's S|P CONTROL refused across edge 1 under the search (holds on pushed head) — search regression, UNTRACED.
- suite fast set (--profile ci): 48/48, 1.5 s summed. Sym walk 67.3 s (main 74.0, head 109.6). Cuts: unit 1,323 slots cut, 25,290 cuts, 52 cap hits; suite 120 slots, 2,952 cuts, 24 cap hits.
- Tour spring NOT run under the search.
- NOTE: a crash of ~500 rows in the first attempt was my stats TLS recursing in Drop (fixed).
Proposed next if asked: trace band's stuck pair → cylinder at Interval → tour spring.

## Ev ANSWERED PR 8367 (5 Dec 23:14Z), per orchestrator: (1) the embedding QUESTION measures the run itself, on its lane, as an enclosure refined until each margin the run enters resolves; tier 3 keeps NO run; every fixed piece count goes; (2) `[tolerance.measure]` gains "The same holds of any bound a kernel decision stands on: it is refined against that decision, never to a resolution chosen ahead of it." Orchestrator will cut from my measurement report what lands in MY unit (the near side by the search, in the question) and what goes to a second unit (tier 3's kept runs and the far side removed). Precisions: the early refusal = the same decision's in-band arm with a length attached (bracket's HIGH end within the band; justified as "a stranger within the band of a cell of the other face", not "no angle can pass"); a face with no stranger has only a low end. DO NOT start the build on the branch before the orchestrator answers the search report (sent).

## 6 Dec — orchestrator's answer to the search report: STEP 1 (scratch traces, 30-line note) then STEP 2 (BUILD on the branch, start without waiting unless (a) shows a piece losing its cover or (c) shows the old reading past the true distance)
STEP 1 running: step1.sh → t/ (band64, band4096p, band512p with CAD_NR_PRUNE=1; cylI; notchS (search) vs notchF (fixed)); traces STUCK/BRACKET/DROPPED/RUN. Note must also say: whether the same bracket serves the vertex-shared-alone run; which is right for the near side: FROM pieces on the edge's own arc vs the whole carrier (embed/spline-locus coupling), and why; whether one thread walks a pair.
STEP 2 spec (verbatim essentials): (1) home geom_brep::extent, ONE type for the near side's bracket built from the shared edge (curve, span) and the face's strangers (edges AND vertices) at the question's scalar; gives low, high, one step (cut the pair holding the low end, longer piece in two; prune by the high end; says when nothing can be cut); deterministic best-first; starting partition a named structure constant: pin same verdict from a start of 2, 4, 8. (2) Caller: the question where extent_of is read (parts, curves_off, vertex reading if same run): evaluates ITS margins at both ends: pass at low → pass; fail at high → in the band as today; else step and ask again; HIGH alone within the band → refuse at once as the same decision's in-band arm (no new named decision) carrying the two parts and the length; cuts counted per pair of faces and shared cell against ONE named constant; reaching it = budget refusal that says so; no sine/band/ratio in the reader's signature. (3) Tier 3 keeps NO NEAR run: remove the near slots my branch added; main's far-run slots, keep_fan_runs, far side for a face with no stranger stay as main (second unit: work/embed/a-run-behind-a-verdict-is-a-bound-read-at-a-resolution-chosen-ahead-of-the-decision.md, read "What the build owes"). (4) Bracket lives with the pair's walk, only tightens; check whether one thread walks a pair; pin verdict independent of walk order. (5) Taken: clamped foot; Gauge point+piece forms as methods on conic-run's Gauge with coords helper (merge origin/embed/conic-run at its head, again when it moves; origin/main once landed); Opening::Between etc as pushed; NO fixed piece count for the near side anywhere. (6) Pins: rounded cylinder, band, hole in every pose main runs; a strip swept toward the band on a spline edge and on a conic edge; one row at 1.5 bands on a curved edge; closed-form rows unchanged; a crossing body beside every arm that certifies; mutants BUILT red by name tree clean: step cuts nothing; prune inverted; a margin's pass read at the HIGH end (red on an in-band strip AND a crossing body); early refusal off; cut count unbounded. (7) Acceptance: no main-certified body refuses on head (1e-9 whole sweep WITH slow set, then 1e-6, 1e-12, tour walk with the spring by name); `the_controls_are_embedded_whole` (revolved notch) excepted BY NAME while main's regression is open. (8) Cost: each added/edited row alone in gate profile; Sym walk; cuts total, most on one pair, how often the constant is reached, over sweep and tour. Commit+push each coherent step. Review DUAL on a frozen head. Coupled lanes: embed/wedge-clears (injective::strip reads extent_of), embed/spline-locus.

## 6 Dec — STEP 1 note SENT; I RECOMMENDED A FRESH LANE for Step 2 and asked where to put the prototype patch. Waiting for the orchestrator's choice (fresh lane vs me). Nothing running. Branch still c96eff0be2.
Step-1 results: (a) band = hypothesis (ii) parallel strip (covers present; pieces too fat; 88 pairs waiting). With cap 4096 + prune (CAD_NR_PRUNE=1): PASS 49 s (main 49.6); brackets 1.271e-3/2.279e-3 in 122 cuts (65 pairs, 268 readings) and 3.18e-4/5.70e-4 in 278 cuts (129 pairs, 580 readings); cap 512 also passes (53 s). (b) cylinder at Interval: `injective::Facts::of`'s `lever` closure drops runs decorated `Trv` (~1.0), made by my scratch readings at a box scalar (quotient with divisor enclosure touching zero) — build must keep clamped foot & gauge certified at a box scalar. (c) notch S|P: concentric circle rims: fixed counts 5.0000e-5 (= truth, whole-circle form); search 0 at the 64 cap because my prototype's `read` omitted the whole-circle form → keep per-kind closed forms (piece about a whole circle; gauge about a whole ellipse) inside the low end's max. Old reading NOT past the truth.
Answers given: same bracket serves the vertex-shared-alone run (degenerate shared edge); FROM = the edge's own span for the near side (whole carrier is the far side's notion; one type should give either); the walk is single-threaded (no par_iter in clearance.rs/injective.rs).
Prototype patch: ~/.local/share/cad-work/near-run/search-prototype.patch (624 lines, diff of scratch worktree mine/ against c96eff0be2): switches CAD_NR_FOOT, CAD_NR_REFINE, CAD_NR_GAUGE, CAD_NR_CONIC, CAD_NR_CIRC, CAD_NR_SEARCH=<cap>, CAD_NR_PRUNE, CAD_NR_STAT, CAD_PARTS_TRACE, CAD_PARTS2.
If told to build Step 2 myself: start with item 5 (merge origin/embed/conic-run; clamped foot + Gauge methods with closed-form rows) and item 1 (the bracket type), push each step.
