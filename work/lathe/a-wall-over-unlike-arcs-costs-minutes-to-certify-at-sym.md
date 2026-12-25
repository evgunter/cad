---
id: a-wall-over-unlike-arcs-costs-minutes-to-certify-at-sym
kind: issue
title: A lofted wall over arcs of unlike angles, one of them wide, takes minutes to certify where an angle is a symbol
status: open
opened: 2026-12-25
priority: P2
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
| 0.4, 0.3 | 1.6 | 2.0 |
| 1.0, 0.9 (two pieces each) | 5.2 | 141 |
| 2.0, 1.0 (three pieces and two) | 9.8 | 145 |

One run each on main `33f0eec76` and the branch merged with it. Nothing is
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

## The bound is read by its number now (2026-12-25)

The second way above, for the rims: `weighted_row::RowSpans::distance` hands
back its supremum as one number over the box, as PR 11061 does for a wall's
stretch, and so is the miss at each station along such a row
(`pcurve_cache::schedule_residuals`). Neither was ever proved zero. In a debug
build at the budget above, `loft_of(&[b, b'], 1)` with `b` a symbol:

| Bulges | Main `bd8aaf0daa` | Before | After |
|---|---|---|---|
| 0.4, 0.3 | – | 7.0 s | 5.7 s |
| 0.9, 0.8 | – | 32 s | 10.5 s |
| 3.0, 2.9 | 14 s | stopped past 6 minutes | 33 s |

(The bulges are not those of the first table, whose rows were not timed
again.) `a_loft_computes_its_walls_in_t::a_wide_arcs_walls_certify_without_writing_out_their_stretch`
holds the last to 10 million operations on rationals. It takes 3.3 million,
and 2.9 million on main.

**Left**: 24 s of the 33 is one read, the probe that picks which boundary row
a rim lies on (`edge_nurbs::probe_miss`, `IsoImageRead::ArcRowDirection`). It
asks the symbolic tier for the largest of three misses.

It does not reach an analysis over a box today: a loft with an arc is refused
at `Sym<Interval>` before its walls are made, on main as here
(`CarrierWeightNotAPoint`: the arc's weight is wider than a point).
