---
id: what-the-fitted-spans-left
kind: issue
title: What the fitted spans left: a spline pair is not asked for shorter spans, one door has no row, and small tidies
status: open
opened: 2026-12-26
priority: P3
cost: E
---

Left by PR 11224 (`a-fitted-section-holds-a-span-for-every-step-of-its-march`).
None is a wrong answer.

1. **A spline pair's branch is not asked for shorter spans.** A marched
   branch and a spline wall's against an implicit partner are read again on
   shorter spans where a reader past their certificate refuses them
   (`ssi::finer_marched`, `spline_implicit::listed`). Two spline walls'
   are not (`crates/geom-brep/src/pair_section/spline_pair.rs`,
   `ssi::pair::branch_witness`): a refusal of a branch's cells stands, and a
   branch whose witness no slice isolates is listed without one. No pose is
   known where shorter spans would answer.
2. **No row catches the accounting's wider tube never asked**
   (`ssi::accounted_r3`). A reviewer's pose that needs it is a torus and a
   cone at ε 1e-6, `w4` seed 2030 of branch `sect/review-11224-r1` at
   42f1e48d8 (`review-11224-r1/second/`).
3. **No row catches a section dropped whole where its finer round is
   refused** (`Whole::finer` in `pair_section/spline_implicit.rs`): the
   section as read is kept, by inspection.
4. **The Greville abscissae are written four times**, once for use
   (`carrier_image::greville`) and in three test files
   (`pcurve_cache/analytic_image_rows.rs`, `pcurve_cache/analytic_net_rows.rs`,
   `contact/two_walls_rows.rs`).
5. **A round of halved gaps that would pass the march's budget is dropped
   whole** (`sampled_between`, `ssi/refine.rs`): the halves that were good go
   with it, and the samples stay as the round before left them.
6. **A branch ended at a crossing that is not its own is refused at many times
   the cost.** `ssi::ends::tests::what_passes_the_filter_is_refused_by_the_certificate`
   takes 152 s at f2b2d622da and 5.4 s on main at fcca7d44a4, on one 4-core
   box at ε 1e-9. It took 16 s here before PR 11815 (a settle ends at its
   target or its count) was merged in. Of four stacks taken 18 s apart, three
   are in the chart tube's ladder of a branch being certified
   (`certify::chart_ladder`, over `ChartRows::part`) and one in the carrier's
   image (`carrier_image::follow`), all under `refine_from`. Which of the
   row's walls takes it was not read, and no operation is known to meet it.
   Since 2026-12-31 a ladder reads a pcurve's chain once for all its rungs. On
   another, slower box the row took 268 s at e0e44c742c0 and 148 s with that, the
   two run side by side. What is left is spread over the carrier's image, its
   projected certificate and the fit.
7. **`Pieces::rate_near` may have no work left** (`crates/topo/src/injective.rs`).
   It meets a sliver's rate with a longer stretch's, since a net's rate over a
   sliver used to hold zero whatever it was. `stretch_rates`
   (`pcurve_cache/rate.rs`) reads it within its rounding now, so for a net the
   longer stretch adds nothing. Whether another kind of chart curve needs it
   was not read. Its two rows hold the sliver's own reading as well.
