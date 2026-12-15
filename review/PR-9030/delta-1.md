# Delta read of PR 9030 (`chart-turns`), fix pass 1

Frozen head `87d24e63fe3a82f475acb6a2b508f4d686c1661b`, confirmed with
`git rev-parse HEAD`. The first review read `de7eb9c6f0`
(`oneround/review-chart-turns-37685333` @ 554ef9779a). The fix list is
`briefs/chart-turns-fix-1.md`. The delta is two fix commits (`8d015fca1`,
`42d6cd225`), a merge of `origin/main` (`b78c2ee9f`, main at `c7aaae1b8`),
and the state sync (`87d24e63f`).

## VERDICT: MERGEABLE-AFTER

Two small items remain, both written down:

1. **File `on_canonical_sheet`'s `chart_slack` as owed a re-posing.** The
   merge put it back as main has it. The body and the module doc say so,
   but no `work/` row carries it (D1). It belongs in a section of
   `the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps`
   or in a row of its own, giving the `pole_part_rows` count.
2. **Correct two sentences in the PR body that the merge made false.** One
   says "six of main's `pole_part_rows` refused"; seven go red (D1). The
   other says "`few_ulps` is now private to these readings"; it is
   `pub(crate)` again (D2).

Everything else on the fix list is FIXED, FILED, or NOT TAKEN under a
ruling. Every mutant I planted is red on a row. The hosted run is green.
No body class moves unstated, as far as I could find (D3).

## Per item

The fix list's items and the first review's findings, in one list:

- **Fix 1 / M2, `injective.rs` `on_sphere`: NOT TAKEN (ruling a) and
  FILED.** `on_sphere` is still exact. I traced its reader. In
  `posed_extent` (`injective.rs:6040-6045`), a no returns `None` before any
  piece is placed. The doc says the pose then places by the cell alone, so
  a no costs precision and never refuses. The narrowing is stated in the
  body under "Another formula", with counts. It is filed as
  `work/oneround/stored-latitude-circles-a-few-ulps-off-their-sphere-fall-back-to-the-cell-in-a-pose.md`:
  P3, `design: true`, parent `site-rounding-charges-owed-a-re-posing`. That
  row holds the mechanism, a three-way count table, the worst offset and
  the result on the 126 bodies, and an open question that names no
  candidate. Facts only, as the ruling asks. **sure**
- **Fix 2 / M1, `injective.rs:10479` `under_a_turn`: FIXED.** It is now
  `lo.is_finite() && hi.is_finite() && !whole_turn(t0.lo(), t1.hi())`, the
  same outer ends the old `span_width` read, and `span_width` is deleted.
  The new row
  `a_closed_edge_stored_over_a_whole_turn_is_not_under_a_turn` is red on
  the old form `hi − lo < TURN` (mutant `multi`, below). The body counts
  1,500 differing reads, all from that row. I re-derived the number: in
  python, 1,500 of the row's 2,178 starts have `fl(t0+τ) − t0 < τ`.
  **sure**
- **Fix 3 / M4: FIXED.** The row
  `an_extent_an_ulp_short_of_a_turn_is_known_not_wrapping` was lifted
  verbatim. Both of the review's ±1-ulp mutants go red on it (`fwd`,
  `bwd`, below). **sure**
- **Fix 4 / M5:**
  - `iso_bounded_domain`'s `closes_in_chart` guard: **FIXED.** It was
    extracted into `bounds_the_patch` (`clearance.rs:4507`) and pinned by
    `a_loop_that_winds_a_period_bounds_no_whole_patch`, which is red with
    the guard off. **sure**
  - `continues`' far-key disjunct: **FIXED.** The row
    `a_total_holding_a_turn_continues_only_where_the_far_ends_are_one_vertex`
    is red with the disjunct forced. **sure**
  - `posed_extent`'s within-row meet: **NOT TAKEN (ruling B).** The
    argument for keeping it is in the body. I checked that a failing check
    returns `None` (`injective.rs`, `if j > 0 && prev.is_some_and(|p|
    !meets(p, lon)) { return None; }`) and that nothing before it has
    pushed onto a granted hull. The hull is returned only at the function's
    tail. **sure**
- **Fix 5 / M3: FIXED.** The P1 row's first section no longer has "the
  datum that joins them is the meet … a re-posing that reads a corner's end
  as the meet alone". "What is needed" became "What is open", with no
  candidate. The sheet section's two candidates are gone. The measurements
  are now marked as taken on an experimental tree. **sure**
- **Fix 6, merge and gate counts: DONE, with D1 and D2.**
  `bare-rounding-sites.tsv` still has `injective.rs prod 1`, which is
  `few_ulps`'s `f64::EPSILON`. The `separation.rs` row is still dropped. The
  lint job is green. **sure**

## Probes and mutants re-run on the frozen head

The first review had no MAJOR, so no probe that demonstrated a MAJOR was
owed. I re-ran its mutants, and added two of my own.

| mutant | site | red rows |
|---|---|---|
| `fwd`: `lo + TURN <= hi.next_up() \|\| …` | `whole_turn` | `an_extent_an_ulp_short…`, `a_closed_edge_stored…` (its ulp-short case) |
| `bwd`: `… \|\| lo.next_down() <= hi - TURN` | `whole_turn` | `an_extent_an_ulp_short…` |
| `multi`: `under_a_turn` as `hi - lo < TURN`; `continues` far key → `true`; `bounds_the_patch` guard off | three functions, each row calls its own directly | `a_closed_edge_stored…`, `a_total_holding_a_turn…`, `a_loop_that_winds…` |
| `under_dn`: `!whole_turn(lo, hi.next_down())` | `under_a_turn` | `a_closed_edge_stored…` |
| `on_canonical_sheet` exact (`low.lo() <= lo && hi <= high.hi()`) | merge check | 7 of 70 `pole` rows, all `clearance::pole_part_rows::*` (D1) |

Unmutated head: the 24 rows matching the turn, continues and patch filters
pass. The production tree was confirmed clean (`git status`) after each
mutant.

**`whole_turn` and `under_a_turn` at ±1 ulp of a turn** (python, IEEE
doubles, 100,000 starts per scale). Spans are stored as `(x, fl(x+τ))` and
`(fl(x−τ), x)`, then moved by an ulp:

| scale | exact, either way | +1 ulp (hi up / lo down) | −1 ulp (hi down) | −1 ulp (lo up) |
|---|---|---|---|---|
| 1 | 1.0 whole | 1.0 whole | 0.0 | 0.0 |
| 10 | 1.0 | 1.0 | 0.297 | 0.302 |
| 100 | 1.0 | 1.0 | 0.402 | 0.408 |
| 1000 | 1.0 | 1.0 | 0.079 | 0.078 |

At a stored whole turn and past it, both disjuncts read *whole*, so
`under_a_turn` reads *not under* at every start. An ulp short reads *whole*
at up to about 40 % of starts. That is the conservative side at every
reader: `under_a_turn`'s three readers (`injective.rs:10448`, `10463`,
`11590`) take it only as a conjunct that grants. This agrees with the first
review's N1 proof: `fl` is monotone and `TURN < 2π`, so a true turn never
reads short. `under_a_turn`'s ends are the enclosures' outer ends, which
widens the span, again on the conservative side. **sure**

The `whole_turn` row's ends were cut from 19,998 to 2,178 (S2). The
`hi − lo` mutant is still red from 2.2. Each single-disjunct mutant fails
on 37 of the 2,178 ends (python), so both stay red.

## New findings from the delta

### MAJOR

None.

### MINOR

**D1. `injective.rs:4377` `on_canonical_sheet`: the slack the merge put
back is stated but not filed, and its count is off by one.** Before the
merge the unit had this site exact (`42d6cd225`). The merge took main's
`low.lo() − chart_slack ≤ lo ∧ hi ≤ high.hi() + chart_slack`, because main's
`sphere_pole_slivers` (`injective.rs:3986`) reads it over evaluated boxes
that run past a pole by their own width.

- **Is it the only charge left on this path?** Yes, on the pole-sliver
  path. The other `chart_slack` there, `POLE_REACH_SLACKS · chart_slack`
  (`3973`), only prunes cost, as its comment says. The boxes themselves
  are read with no slack (the "What it concedes" paragraph).
- **A second reader takes the restored slack.** `on_canonical_sheet` is
  also read at `injective.rs:4317`, which the pre-merge branch had exact.
  Main reads that site the same way, so head equals main there.
- **Stated:** yes, in the body ("Left charged"), the module doc
  (`injective.rs:91-94`) and `chart_slack`'s doc.
- **Filed as owed a re-posing:** no. `grep -rn on_canonical_sheet work/`
  finds only an unrelated embedchart row. The P1 row's title and its sheet
  section cover `sheets`' periodic overlap alone.
- **The count:** made exact, it turns **seven** `pole_part_rows` red, not
  the body's six. DEMONSTRATED:
  `a_cell_holding_its_face_only_at_the_pole_is_read_as_the_pole_and_parted`,
  `a_pole_cell_its_face_holds_off_the_pole_is_read_whole`,
  `every_arm_of_the_boundarys_reading_is_asked`,
  `the_cap_corners_cell_above_its_rim_is_read_whole`,
  `the_two_lunes_pair_at_the_budget_is_discharged_unsplit`,
  `the_memo_keys_the_side_and_a_capped_cell_is_not_read` and
  `no_face_point_of_a_read_cell_lies_off_its_slivers` (`test result:
  FAILED. 63 passed; 7 failed`). The body's six may count only the rows
  that "refused to name a pole sliver". The seventh panics at
  `clearance.rs:12401`, inside a loop.

Confidence: **sure** that it is unfiled and on the count.

**D2. The PR body's "`few_ulps` is now private to these readings" is false
on the head.** `injective.rs:2537` is `pub(crate) fn few_ulps` again,
because main's `clearance::pole_part_rows` imports it
(`clearance.rs:11826`, used at `11934`, test only). No production reader
outside `injective.rs` uses it, so only the sentence is wrong. **sure**

### NOTE

**D3. `under_a_turn`'s change on bodies.** Main read a closed edge stored
as `(t0, fl(t0+τ))` as under a turn at about 14 % of nonzero starts. Where
that edge is `o`, it granted `walls_run`, `ruled_run` or `alone_run` a run
reading whose premise ("a conic meets each point once over less than a
turn") such an edge breaks. The head grants none. So a body that read *Holds* on main
only through such a grant would now take another reading. The body
reports no verdict moved over the `topo` and `sweep` fast sets. The hosted
`test (kernel)` job is green across the workspace. Starts at `0` read the
same on both, and closed circles from a revolve are stored from 0. I built
no body that reaches the case. It would need an imported closed conic with
a nonzero start. If such a body exists, the old grant was the unsound
side. **likely** harmless; BY-INSPECTION.

**D4. The cone graze row's hosted time grew from 1,738 s to 2,884 s.** The
row is
`a_cone_cut_a_millionth_past_a_graze_runs_out_of_pairs_and_a_hundred_thousandth_is_embedded`,
first review's run against this one (job 152405920866). It passes. I did
not separate runner variance from the merge or the fix pass. **unsure**

## Style (delta only)

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 was **not** exercised
end to end. `injective.rs` is about 56,000 lines. I read the delta's hunks
and their neighbourhoods: `whole_turn` and `wraps`; `sphere_pole_slivers`'
proof and head; `on_canonical_sheet`; `posed_extent` and `on_sphere` whole;
`continues`, `under_a_turn` and its three readers; `through_of`'s doc; and
`clearance.rs` `iso_bounded_domain`, `bounds_the_patch` and the new row.

- **Q1, `injective.rs` rows `a_span_a_turn_on…` and `a_closed_edge_stored…`.**
  The same ladder of ends,
  `(1..100).map(|i| f64::from(i) * 0.1).chain((10..1000).map(f64::from))`
  followed by `flat_map(|x| [x, -x])`, is written twice with no shared
  name. A third row on the same question would copy it again. **likely**
- **Q1, `posed_extent`'s `hull[0].1 - hull[0].0 >= TURN`.** It is still a
  third spelling of "spans a turn", next to `whole_turn`, which
  `under_a_turn` now shares. The body discloses it as sound and not this
  unit's. The class is still open, at this site and in `cover.rs`' window
  readers. **likely**
- **Q2, `under_a_turn`'s doc.** "A span that is no number is not either"
  explains an `is_finite` guard that `whole_turn` itself does not have. A
  NaN given to `whole_turn` reads *not whole*, which `wraps` and
  `face_extent` take as the extent being known. NaN handling for this
  question is therefore split across its readers. Probably pre-existing;
  not traced. **unsure**
- **Q3.** Every row the fix pass added goes red on a mutant shaped like
  what it names (table above). The `continues` row builds its span from a
  hand-set enclosure `[TURN⁻, TURN⁺⁺]` rather than from a body. That is
  fine for a unit row. **sure** (no finding)
- **Q4, `span_width`.** No code references are left. The removed doc's
  pointer at `through_of`'s cap has no successor, but `through_of`'s own
  doc carries the cap. The only remaining mention is a historical line in
  `work/embedchart/log.md:495`. **sure** (no finding)
- **Q5, the module doc's sheet bullet (`injective.rs:86-97`).** It now
  names `on_canonical_sheet`'s slack and matches the code. **sure** (no
  finding)
- **Q6, D1.** A narrowing is disclosed but not scheduled. Also, the
  `whole_turn` row's ends were cut ten-fold (S2) and the body does not
  mention it. Both mutant shapes stay red, so this is only a disclosure
  gap. **likely**
- **Q7, `bounds_the_patch`.** It was extracted only so a row can state a
  lift directly, which is reasonable. `iso_bounded_domain` now ends in
  `is_ok_and(|rows| bounds_the_patch(&rows, (u, v)))` and reads well.
  **sure** (no finding)

## The run, step by step

**CI 49502049379** on `87d24e63`: success.

- change filter: ok.
- lint (fmt, clippy, gates): ok, with doc-gate OK.
- test (kernel): ok. The nextest groups were 8,183, 16, 5,102 and 5,102
  passed, none failed.
- corrupt input: ok.
- mesh budget meter: ok.
- slow set: ok, **128 of 128 passed** (16 slow). The cone graze row
  passed in 2,883.8 s (D4).
- gate ok: ok.
- The tools, demos, viewer, sym, step export, python and interval jobs
  were skipped by the change filter.

**Closure 49502049185**: success. The groups were 5,784 and 2 passed. The
"closure red reported" step was skipped.

**No red to attribute.** Main's clevis audit red, which the first review
saw, is gone, consistent with 42fc0310e3f being in the merge.

## What I executed, and what I only read

Executed, with my own `CARGO_TARGET_DIR` in a session scratch directory.
`Compiling topo` was seen on every build.

- The fix pass's rows and their neighbours on the head (24 pass).
- Mutants `fwd`, `bwd`, `multi` (three sites) and `under_dn`, plus the
  merge check with `on_canonical_sheet` exact. All were reverted, and the
  tree was confirmed clean.
- Python arithmetic: the ±1-ulp table; the 1,500 of 2,178 count; and the
  37-of-2,178 single-disjunct survival check for the cut `whole_turn` row.
- The hosted runs, read job by job from the run records and logs.

Read only:

- `posed_extent`'s `None` paths (rulings a and B).
- The two filed rows and the P1 row's diff.
- The merge's effect on `injective.rs`, `cover.rs` and `separation.rs`.
  The PR's diff against main after the merge differs from its diff before
  the merge only in `on_canonical_sheet`, `chart_slack`'s doc, the module
  doc's sheet bullet and `few_ulps`' visibility.
- D3's body consequence.

I did not re-run the `sweep` batteries or the slow set locally, and I did
not re-run the `on_sphere` latitude-circle counts. Ruling (a) settles
`on_sphere`, and I took the counts from the body and the filed row.
