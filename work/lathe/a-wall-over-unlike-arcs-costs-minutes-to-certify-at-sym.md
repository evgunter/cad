---
id: a-wall-over-unlike-arcs-costs-minutes-to-certify-at-sym
kind: issue
title: A lofted wall over arcs of unlike angles, one of them wide, takes minutes to certify where an angle is a symbol
status: open
opened: 2026-12-25
priority: P1
cost: M
---


Found while building
`work/lathe/a-lofts-refined-arc-sub-walls-crease-between-their-sections.md`.

A loft of two sections, a square whose right side is an arc, built at
`Sym<f64>` with the lower arc's bulge a parameter and the budget that an
analysis ships with (4096 terms, degree 128). Release build, seconds, before
the wall was one and after:

| Bulges (below, above) | Before | After |
|---|---|---|
| 0.4, 0.4 | 2.1 | 2.6 |
| 0.4, 0.3 | 2.0 | 2.3 |
| 1.0, 0.9 (two pieces each) | 7.3 | 174 |
| 2.0, 1.0 (three pieces and two) | 11 | 156 |

The `174` was read beside a build, so it is high by some part. Nothing is
refused and no answer changes. What the same walls cost at `f64` is on that
row.

**Where it goes.** Stacks sampled over the last row stand in the normal form
(`geom_core::sym::form::mint`, `Form::recip`, `gcd::squarefree`), called for
the margins of the rows' certificates: the struts'
(`pcurve_cache::seam_envelope`) and the rims' (`envelope_verdict` on
`weighted_row::RowSpans::distance`). The common weight of a strip with a
joint is a quotient, since `skin::joint_factor` solves for the factor that
makes it smooth there. Each control point is divided by that weight, and the
certificate multiplies it back.

**Ways to look at first**, none tried:

- Clear `joint_factor`'s denominators, so that the weight is a polynomial in
  the sections' own. The weight at the strip's ends is then a constant and
  not 1, which the neighbours' struts read.
- Read the certificate's bound without its expression where it is a supremum
  over a net, which no identity helps.

It matters to an analysis over a box (`crates/editor-core/src/drive.rs`),
which replays the document at a symbol for every dimension that varies.
