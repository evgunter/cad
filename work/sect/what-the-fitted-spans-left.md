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
4. **`COVERAGE_CELLS_PER_BOX`** (`pair_section/ruling.rs`) caps a debug
   assertion's walk by the tube's boxes, and the cells follow the pair and
   not the boxes. A cap that followed the chain's length would not have to
   move when the spans do.
5. **The Greville abscissae are written four times**, once for use
   (`carrier_image::greville`) and in three test files
   (`pcurve_cache/analytic_image_rows.rs`, `pcurve_cache/analytic_net_rows.rs`,
   `contact/two_walls_rows.rs`).
6. **A round of halved gaps that would pass the march's budget is dropped
   whole** (`sampled_between`, `ssi/refine.rs`): the halves that were good go
   with it, and the samples stay as the round before left them.
