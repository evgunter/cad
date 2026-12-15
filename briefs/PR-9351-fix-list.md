# PR 9351 (the one division of the turn) — fix list

Frozen head reviewed: `e59df31466`. Both reviews: APPROVE-WITH-FIXES, no
MAJOR. This is the adjudicated union. Each item says what must be true
afterwards; how is yours unless it says otherwise. Where you disagree
with an item, say so in the report with the reason instead of doing it.

Take both reviewers' rows first, as ordinary tests, by merging
`origin/tesslane/review-division-first` (`0bdbbb9103`,
`one_division::a_run_whose_charts_start_or_wind_differently_reads_one_division`,
slow set) and `origin/tesslane/review-division-second` (`b37c81b3b`,
`division::tests::review_a_chain_of_near_lines_is_one_line`, red until F1)
into `tesslane/one-division`. Neither had clippy or
`check-slow-set-names` run on it: run lint on the merged tree. Rename a
row freely so its name states what it pins.

## Code

- **F1. Lines that chain are one line.** `division::lines_at` reads each
  cluster against its first member, so a, b, c with a~b, b~c, a≁c come
  out as lines at a and c; a rim that owns b then keeps b and takes c,
  two chord points under the merge apart. A fixed point within the merge
  (or the resolution) of any member of a cluster is of that cluster. The
  line stands where the text puts it (a rim's end; the lesser in the
  division's angle where both are ends). Add the triple to
  `a_rims_chord_points_stand_more_than_the_merge_apart`. The fn doc
  ("at its first member") and the module doc ("the least of them in θ")
  say one thing afterwards.
- **F2. The piece left is read with every decline applied.** `lay_run`'s
  `declinable` loop reads each point against its neighbours as laid, and
  `tessellate::read_once` lays the union of every face's declines with no
  further read. Two neighbouring declines on one rim leave a piece the
  bound was never read against. The README promises "the piece left stays
  within the sizing's bound on a rim piece". Afterwards: at the laying
  that applies a declined set, every rim piece that spans a declined
  point is within the bound; where one is not, the line stands ("elsewhere
  the line stands, and a fold there is corrected or refused as any
  other"), by a rule that reads no order of faces, rims or points. A row
  one level down (a hand-built declined set of two neighbours) is enough.
- **F3. A declined point names one angle.** `DivisionPoint { run, k }`
  names a point by its index, and the laying that applies the declines
  settles the count again with those lines absent (`settle`'s
  `one_between` reads the lines; the lens fixpoint may add points). Where
  it settles at another count, k names another angle, which is dropped
  with no `declinable` read. Afterwards no point is dropped whose
  `declinable` was not read as true at the count it is dropped at. A row.
- **F4. `tessellate::touched`'s second loop** (faces whose reading of the
  division changed though none of their chords did): with it removed
  every row of `division::tests` and `one_division` stays green. Pin it
  with a row that goes red without it, or delete it if nothing needs it.
  Its doc ("no row tells the two apart") goes either way.
- **F5. `division::runs`' `by_face` / `by_edge` sorts**: with them
  removed every row stays green, and `the_division_reads_no_order`
  reverses a Vec the code re-sorts. Delete them if the inputs' own order
  makes them redundant; otherwise make the order row go red without them.
  (Ruled: the same solid keyed otherwise dividing at another phase is not
  "order visited". The division's zero is the least-keyed face's chart
  zero, and a face's key is part of the input. Nothing to change.)
- **F6. Can valid input reach `assert_route`'s panic?** Two faces of a
  run whose axes are coaxial only within ε were not tried. One probe
  (e.g. the torus ∪ ball with the ball's axis off by a fraction of ε, at
  the three ε rows). If it panics, the disagreement is a typed refusal or
  the tolerance is derived from what ε admits; if it holds, say what was
  tried in the row's doc.
- **F7. `unreachable!` for `Answer::Declines` at the fold** is held by
  convention. If a type makes "declines are resolved before the fold" in
  a few lines, do it; if not, leave it and say so.

## One rule in two places

- **F8.** `division::settle`'s `one_between` and
  `trimmed::repeat_columns` spell one guard with different conditions
  (k≠0, the merge, the half-span). `division::rim_of`,
  `trimmed::straight_row` / `straight_sides` ("holds v (a rim)") and
  `ruled_walk::rim_runs` each read "is this edge a rim". `division::asked`
  re-reads "who lays a lattice" beside `trimmed::lattice_row`. For each:
  one home where the question is the same; where the questions differ,
  say in the report what each asks that the other does not. What is the
  same question and too large for this pass is filed at its true band
  (two implementations of one logic is P1 by `work/README.md`).

## Tests and measured claims

- **F9. The measured window has no guard.** The README says the fold
  read "fails to resolve two chord points 1.5 allowances apart and
  resolves them at 2, at every tube radius and scale tried", and
  `LINE_MERGE` / `LINE_RESOLUTION` are picked against that window.
  Nothing re-takes it. A row that goes red when the window moves (a
  couple of radii and scales is enough), or the reason it can have none,
  written at the claim site.
- **F10. `one_division::holds_the_division`** reads any equal-y,
  equal-ρ polyline as a rim and any non-boundary torus point as a lattice
  point; on the unmutated head it went red on a reviewer's bodies for
  those reasons. Its doc says what it reads and no more, or it reads
  what its doc says.

## Text

- **F11. Readers left on the old count.** `tessellate.rs`
  `tessellate_impl` / `read_once` docs and `types.rs` (near l.196) still
  say "one chord more on each of its curved edges"; `division.rs`'s
  module doc omits the raised run's second settle and `declinable`;
  `division::lay` says "no row reaches it" of the fixpoint bound with
  nothing scheduled. Fix these, and sweep the class: `budget.rs`, the
  meter rows and `docs/TESS-BUDGET.md` for per-edge chord counts the
  division ended. Report the pattern and what it could not match.

## To file (no code change here)

- **F12.** Add to
  `work/tesslane/a-rim-a-spline-face-holds-is-divided-without-that-faces-ask.md`:
  `asked` also skips a lattice face that holds a rim's edge and is not in
  this run (`members.rows.contains_key(&h)` → continue: a torus's tube
  circle against a pipe wall, a sphere about another axis), and the
  division overwrites the chain `tighten` gave that edge. Widen the
  title; keep the id. Not measured; on a torus the tube's ask equals the
  rim's.
- **F13.** One item: the two changes nobody traced (the frustum's
  thin-triangle count 165→166 in `winding_rows`; why the wide-notch
  wall's first triangulation skips the sliver column).
- **F14.** One item: bodies the unit's rows do not build (a run both
  raised and declining, end to end; a two-rim short loop held by a floor
  inside a run, unraised and raised; chains of three or more faces and
  closed runs beyond the torus cycle; cone rims at two radii with a
  notch on each).

Not taken: the per-rim bound in `declinable` reading no lattice `hu`
(it is the text's letter, and the δ read with correction holds the
cell); a reviewer's unsure note on interior-point counts.

## Working

`docs/prompts/implementer-discipline.md` stands. Push when coherent;
hosted CI is the verification of record; poll it in the foreground and
report in the same turn. The three slow rows that are main's
(`work/green/main-red-four-slow-mesh-rows-since-prs-9006-and-7272.md`)
stay red and are not yours. Do not edit `work/tesslane/log.md` or the
unit's row (state-sync is the orchestrator's, last), open no PR and post
no comment. Report, in 150 lines at most: per item what changed and
which row reds without it; the size of the pass (lines, files); digests
or counts that moved and why; local checks run; items filed. Then hold
the container.
