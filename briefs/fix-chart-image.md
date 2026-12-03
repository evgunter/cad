# EMBEDCHART — fix pass: chart-image (PR 8050)

You are the **fix-pass implementer** for PR evgunter/cad 8050, branch
`embedchart/chart-image`, reviewed at head `6186177aa7`. Both
reviewers returned **APPROVE-WITH-FIXES**, with no unsound certificate
found.

Read first:
- `briefs/trace-then-fix-common.md` (same branch): mechanics, local-run
  limits (dev profile at opt-level 1; release builds run out of memory)
  and PR conventions;
- the PR body and its diff.

Work on the unit's branch. Merge `origin/main` first, with a merge
commit, never a rebase.

The reviewers' probe rows are on their branches; take what you need:
- `origin/embedchart/chart-image-review-A` (`cc82232da`):
  `pcurve_cache/review_a_probes.rs`, `injective::review_a_probes`;
- `origin/embedchart/chart-image-review-B` (`b4c6e87e0`):
  `pcurve_cache/rate_probe_rows.rs`, `injective_probe_rows.rs`,
  `scripts/review_B_mutants.py`.

Land probes as proper rows with names that say what they pin. Do not
land `probe_`/`review_` names or the mutant script.

## Fixes (all required)

1. **The join straddle is an enclosure, and a pinned one.** The
   finding:
   - In `ChartCurve::reduced`/`raw`, a `t` that crosses the join by
     less than `JOIN_GAP·width` is clipped to `s1` with no shift and no
     widening. `at([0.99, 1+0.9e-9])` on a closed general row misses
     the next lap's value by 3.6e-9 (B's
     `probe_join_straddle_encloses_next_lap`).
   - `wind` accepts ends up to `JOIN_GAP` off a whole turn, but shifts
     by exactly k turns and widens nothing for the gap.

   Make the type deliver what it promises: an enclosure. Widen by the
   measured end discrepancy, or read both sides of the join. Then pin
   the straddle guard: A's `probe_a_piece_straddling_the_join_holds_both_sides`
   goes red when the guard is removed. Show both mutants red.
2. **One meaning per tolerance.** `JOIN_GAP` is used in chart units in
   `wind` and as a parameter fraction in `reduced`. Give each its own
   named constant, and say in its doc why its scale is right. Every
   other tolerance in the module is band-scaled; if this one should be
   too, make it so, or argue why not.
3. **Pin the per-piece rotation θ_k.** Dropping it from the rate, in
   the conic arm and in the net arm, survives every `rate_rows` row.
   Land multi-piece projected rows on rotated branches (B's), plus at
   least one `Interval` row with wide members. Show both mutants red.
4. **Pin or argue the two unpinned `rate.rs` guards** (A's MINOR 1):
   - `rate::sqr`'s zero-crossing branch;
   - `net_rate`'s point hull.

   Build a row that each mutant turns red, for example a carrier off
   its surface for `sqr`, or a net whose weight hull is tight. If one
   truly cannot go red because it is dead code, delete the branch and
   say so.
5. **A deck-sign row independent of `wind`.**
   `a_closed_rows_join_is_read_across_its_lift…` derives its expected
   shift from `wind`'s own `k`. Add A's
   `probe_wind_sign_is_the_rows_own_displacement`, or equivalent:
   expectations from the row's own end displacement, on a mirrored
   chart too.
6. **`monotone_run`'s every-piece check.** Its comment says it is
   load-bearing for `Form::Row`. Write the mutant that drops it, and
   show a row red. If none goes red, add the row.
7. **Pin the fitted extent.** `clearance::row_of` now gives `Fitted`
   rows an extent (the fitted net's hull) where it gave `None`. Add a
   row that holds a fitted row's extent over its image.
8. **Docs:**
   - `injective.rs` `Boundary::extent` (~:403-408) still says `None`
     where "a row has no closed form".
   - `rate.rs`'s module doc refusal list omits `NetUnbounded` and
     `NotASpan`.
   - `Form::of`'s "a general or fitted row, no body reaches" is an
     invariant nothing enforces: make it refuse typed, or reword it as
     a fact that is checked.
9. **One home each** (both reviewers, sure):
   - `rate::scale`/`add` duplicate `projected.rs`'s private
     `scale`/`add`, and `ProjectedImage::rate_box` uses one of each.
     Keep one home.
   - `rate.rs`'s `iso_arc_rate_box` `inside` repeats `chart_box`'s
     IsoArc bracket test word for word: share it.
   - The "lo ≤ hi && finite → `from_bounds`" `range` closure appears
     three times (`ChartCurve::raw`, `ChartCurve::rate`,
     `clearance::row_of`): one helper.
10. **The PCERT row.**
    `a-chart-images-rate-and-enclosure-are-each-spelled-twice-in-geom-brep-and-in-the-injectivity-certificate`
    does **not** close with this PR. Its certificate half is done.
    Rewrite its body in place, keeping its history, to the residue:
    - `speed.rs` spells each form's speed beside `rate.rs`'s rate, and
      `iso_arc_rate_box` re-derives `speed::iso_arc_rate`'s bounds;
    - `speed_bound` refuses `RationalGeneral` where `rate_box` reads
      it;
    - `chord_join.rs`'s `v_var` (already filed under honejoin, so link
      it).

    Clear its `rides_with`/`parent` so it stands alone, and leave it
    `ready` at P1. Re-reading `speed_bound` as `rate_box`'s magnitude
    moves the mesher's chord counts, so it is its own unit.
11. **A stale citation.**
    `work/boxfinish/a-lifted-copy-reads-exact-structure-on-the-value-channel-in-three-lanes.md`
    cites `clearance::wall_of`, which this PR deletes. Append a dated
    note saying where the shape moved (`ChartCurve::of`/`ChartCurve::wall`).
    Do not change its claim. Grep `work/` for other citations of
    symbols this PR deletes, and note each the same way.
12. **File**, do not fix:
    - `plane_curve` rebuilds the plane image (`chart_pcurve_over`) per
      cell, with no cache, which is a likely part of the 10× census
      times. Row in `work/embedchart/`, P2.
    - A hyperbola or parabola section of a cone is minted as a
      `Projected` row over a `Nurbs` carrier while it is an exact
      conic. `FocalSection` takes ellipses only. Row in
      `work/embedcone/`, P2, citing the cone cavities.

## Not in this pass

**The run-past-end refusal stays as it is.** Designers have answered
it, and a separate unit builds the answer on top of this PR. Do not
change `present_curved`'s `Structural` refusal of a run past an
undefined end.

## Done when

- Everything is pushed and CI is run.
- The PR body is updated in place: a "Review fixes" section, and the
  mutants table extended.
- `python3 scripts/work.py lint` passes.
- Your final message lists each fix with its commit and evidence. It
  does not name your model. Commits carry no Co-Authored-By trailer.

Do not merge.
