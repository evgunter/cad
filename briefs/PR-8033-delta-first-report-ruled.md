# PR 8033 — the first delta report's findings, ruled (2026-12-05 02:16Z)

One delta reviewer has reported on e9e285cdbf (APPROVE-WITH-FIXES, no
MAJOR). The other is still running, so more may follow. These go into
the **same one push** as finding 1's cure. Nothing here changes that
ruling.

What held, executed by the reviewer and not for you to redo: 57,255
answered asks on 150 random nets with up to five piece breaks that are
not knots, 0 under the true speed (tightest 1.0003); 90 one-span
rational arcs minted through `chart_pcurve` all answer; the base
differential is identical on all 241 common `mesh` tests; the closed
filter is the right reading (dropping the zero-width part reds a
degree-1 rational net at its right end).

## Fix

1. **A part reading another part's restriction survives every
   committed row** (demonstrated). Mutant: within one knot span, each
   part reads the FIRST part's restricted box
   (`speed.rs` `net_stretches`, the `piece_controls(&inet, part)`
   call). Every committed row and the search stay green; the
   reviewer's probe reds. The reason: the search never gives an image
   more than one piece (`speed_rows::projected` gives one), and the
   quarter is symmetric, so both its eighths read the same lever.
   Cure: the search draws images with piece breaks that are not knots
   (the reviewer drew up to five). Then run this mutant on the cured
   tree, where a part is also halved: the halves are a second place
   the same mistake can sit, so the mutant has two forms (a part
   reading the first part's box; a half reading its parent's or its
   sibling's). Both go in the table with the row that catches each.

2. **`.config/nextest.toml`, the `spline_section_trims` block: "the
   time is the booleans'" is false at ε 1e-12** (measured).
   `a_thin_rod_round_a_balls_pole_meshes`: booleans 138 s, tessellate
   at four δ 10 s, the row's own checks (winding, volume through mass
   properties, sampled distance) 415 s; peak 3.6 GB, reached during
   the first boolean. You were already asked where the 6 GB goes;
   measure it on the final tree and write what you measure. Do not
   thin the row's checks in this unit. Report the seven rows' times
   and peaks at 1e-12 on the final tree and I will rule whether the
   nightly carries them as they are.

3. **`spline_section_trims.rs`, the turned-ball doc**: "the whole
   net's control box holds the axis, and each span's does not" is
   stale. Say what carries the lever on the cured tree.

4. **PR body, "every triangle count the same in 60 cells"**: name the
   corpus it is true of. The cure moves four cells in any case, so
   this sentence is rewritten once, with the count as it ends up.

5. **A third spelling of the charts**: `speed_net_search.rs`
   `charts(major)` beside `speed_rows::projected_charts()` and
   `rate_rows::charts_about(major)`. Item 15 asked for one home. One
   home.

6. **The uneven net literal is written twice** (`speed_net_rows.rs`
   `uneven_net`; `crates/geom/tests/curves/speed_upper_bound.rs`
   `each_spans_bound_is_its_own`). Two crates' test trees cannot
   share it without a new public item, which it does not earn: one
   sentence at each naming the other.

7. **"Which spans an asked range meets" has two spellings**:
   `net_stretches` (f64 `partial_cmp` on held knots, closed) and
   `nurbs.rs` `accel_upper_bound_over` (`structure_bracket`
   comparisons, closed). If one can call the other's rule with every
   answer unchanged, do that. If the two comparisons differ in kind
   for a reason, one sentence at each says the reason and names the
   other. The accel twin's per-span table is memoised (`accel_spans`)
   and the speed one is rebuilt on every ask: do not memoise in this
   unit; file it as a row (`--kind issue --program tesslane`, P3)
   with the measured cost per ask and the site.

8. **`mesh/src/types.rs` `ThroughPole`**: "or one such part is as
   wide as its turn round the axis". As far as the reviewer drew, the
   mint's quadrant cuts make that unreachable for a minted image.
   True the sentence against the cured tree: say which nets reach it
   (a hand-built one) or drop it if halving makes it unreachable
   altogether. A sentence, not a claim you have not run.

9. **`rate_rows.rs:30` keeps its own wrapping sampler**, and the PR
   names only `trimmed.rs` as left out of "one sampler". Use the one
   sampler, or name this second exception in the PR body with its
   reason.

## Your judgement

- `net_stretches`' doc carries three bold sub-headings on a 60-line
  fn. The cure rewrites that doc anyway; keep what earns its place
  (the reviewer names the overlap paragraph as the one that does).
- The search's `true_speed` is a second truth form beside
  `rates::sampled`. That is fine; say so at one of them.

## Not asked of you

- The reviewer did not run `sweep`, `mesh` at 1e-6, five of the seven
  rows at 1e-12, or the main reds on 1a07effb9fa. Your final-tree runs
  already cover these.

Report with the cure's report, one item per line above: done (with
the row or the sentence), or not done and why.
