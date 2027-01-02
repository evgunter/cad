---
id: a-bezier-piece-is-cut-and-halved-in-several-homes-in-geom-brep
kind: issue
title: geom-brep cuts splines into Bézier pieces and halves the pieces in several places, each spelling it anew
status: open
opened: 2026-12-24
priority: P3
cost: M
---

**The finding** (review of PR 10556). Two steps of spline arithmetic are
each written several times. `geom-core` has a home for the first and none
for the second.

**A span's Bézier piece, homogeneous, from its control window:**
- `geom_core::spline::SpanLocate::restrict_windows`, the scalar's own door.
  `geom::cover`'s `piece_nets` and `curve_pair/apart.rs`'s `spline` form the
  homogeneous window and call it, each by its own loop over the spans.
- `geom_core::spline::pieces::span_row`, at any scalar: `one_net.rs`
  (`spans_from`), `contact.rs` (`span_row`), `intersect/section_bounds.rs`.
- `props/quad/cover.rs` (`celled_u`) inserts knots in the whole net, a net
  refined once per insertion, so its time grows as the square of the spans.

**A piece's two halves, by de Casteljau:**
- `curve_pair/apart/nets.rs` (`Net::halves`), on homogeneous `Interval`
  nodes by `Interval::homogeneous_step`;
- `one_net.rs` (`halves`), on any row, by a sum times a half;
- `contact.rs` (`Bern::split_at`), on a scalar row at any `x`, by
  `a + (b − a)·x`.

The three halvings round differently, so folding them moves bits.

**What would close it.** One function in `geom-core::spline` that gives a
curve's spans over a run as homogeneous rows, each with its ends, and one
that halves a row, with the callers above on them.
