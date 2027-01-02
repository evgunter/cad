---
id: a-spline-window-restriction-has-four-spellings
kind: issue
title: The spline-window restriction is spelled four times: SpanLocate::restrict_window, spline::pieces::span_row, NurbsCurve3::restricted and (until PR 6399's fix pass) NurbsCurve3::restricted_nets
status: dispatched
opened: 2026-11-03
priority: P1
cost: M
design: true
refs: [binomial-bernstein-product-and-blossom-have-two-homes-each]
branch: curve/window-restriction
---


Found by PR 6399's delta review (BOXES `cover-edge-doors`, 2026-11-03).

Restricting a spline to a parameter window (de Boor's blossom) has four homes:
- `geom_core::SpanLocate::restrict_window` (`crates/geom-core/src/spline/locate.rs`): the per-scalar door. It runs the plain recurrence at f64 and the certified `SpanRow::restrict` at Interval.
- `geom_core::spline::pieces::span_row`, generic, read by `section_bounds.rs`.
- `geom::NurbsCurve3::restricted`, Interval-only, which certifies each restricted weight positive.
- `geom::NurbsCurve3::restricted_nets`, written in PR 6399 with no weight check. Its third fix pass retires it onto `restrict_window`.

The closed row `binomial-bernstein-product-and-blossom-have-two-homes-each` folded the span blossom's two homes in `geom_core::spline`. This is the same question one level out: which door restricts a curve to a window, at which scalar, with which weight certificate. P1: two implementations of one logic, and spline readers keep adding one.

Signed: (BOXES orchestrator)

## Present state (2026-12-17, main `b88f594306`)

`restricted_nets` is gone: PR 6399's fix pass rewrote it as
`geom::cover::readings::piece_nets` on `SpanLocate::restrict_window`.
Restriction now has homes at two levels, and the fold is a design
choice at each (below).

**Per span, per scalar: two de Boor recurrences outside the certified
one.**
- `SpanLocate::restrict_window`'s default body (`spline/locate.rs`):
  every non-`Interval` scalar, the step `x·(1 − α) + y·α`, poison on a
  wrong window or an end outside the span. At `Interval` it is
  `blossom::restrict_window`, which is `SpanRow::restrict`.
- `pieces::blossom` / `pieces::span_row`: any `Real`, vector or scalar
  rows, the step `x + (y − x)·α`, knots read from any first index.
  Callers: `derivative`'s `Axis::row` (whole-span rows of a window and
  of its derivative windows, at any scalar) and
  `geom-brep/src/intersect/section_bounds.rs`'s span rows (at `Interval`,
  whole spans, plain interval arithmetic).
- `SpanRow::restrict` (`spline/blossom.rs`, every level
  `Certification::between`): the `Interval` door. Called directly by
  `compose.rs`'s Bernstein spans, `ssi/certify.rs`'s span rows,
  `geom`'s `surfaces/nurbs.rs` `read_net`, `NurbsCurve3::restricted`,
  and `derivative`'s tests.

The two generic recurrences compute the same blossom with different
roundings: folding either onto the other moves `f64` (and `Dual`,
`Sym`) bits at one set of callers. At `Interval` the
`x + (y − x)·α` step widens where `α` is exactly 1 (it returns `x`
plus `y − x`, wider by twice `x`'s width, where `x·0 + y·1` returns
`y`), and whole-span rows meet `α = 1` at the upper knot.

**Per curve: three bodies of the span loop** (spans the window meets,
homogeneous channels restricted by the scalar's door, a weight check).
- `geom-brep/src/pcurve_cache/projected.rs` `net_stretches_over`,
  generic `T` and `N` channels, already the one body of
  `piece_controls`, `image_controls_over`, `rate.rs`'s
  `net2_rate_box` and `frame_rate_clipped`. Spans by `span_stretches`
  on the `f64` knots; a stretch end not a knot is `T::from_f64`; no weight check (the
  dehomogenizing callers divide unchecked).
- `geom/src/cover/readings.rs` `piece_nets`, generic `T`. Spans by
  locating the window's `T` ends; a window end not a knot is the
  caller's own `T` (at `Dual` it carries the derivative channel); a
  held knot wider than a point answers `None`; weights by
  `structure_positive`, which at `Interval` refuses an uncertified weight.
- `geom/src/curves/nurbs.rs` `NurbsCurve3::restricted`, `Interval` only:
  each span's channels about a per-span origin
  (`net::homogeneous_about`), the value rows and the derivative rows
  (`SpanRow::restrict_derivative`), `None` on any refusal, weights by
  `certainly_positive`.
- Whole-span relatives: `section_bounds`'s span rows (`span_row`,
  `certainly_positive` in `hull_of`) and `ssi/certify.rs`'s rows
  (`SpanRow::restrict`, an empty row on a refusal).

`geom` cannot call into `geom-brep`, so a single curve door has to sit
in `geom_core::spline` (beside `Knots`) or on `geom`'s curve types.

### The rulings

The four forks below were decided by the CURVE orchestrator on
2026-12-26, on this row's lane's recommendations and measurements.

1. **One plain step, `x·(1 − α) + y·α`, in one body.**
   `pieces::span_row` is the generic recurrence, for `restrict_windows`
   at every scalar but `Interval` and for the span rows; the difference
   step, the body by whole levels and both degree switches go. Why: the
   difference step reads `x` twice, so an enclosure widens about threefold
   a level, and the body by levels cost the degree's cube for the same
   answer. `SpanRow::restrict` stays as the `Interval` body, since its
   certified step leaves a row about half as wide as the plain step does.
2. **The curve door is in `geom_core::spline`, in two layers.**
   `Knots::pieces_over` yields a window's pieces and
   `KnotPiece::restrict` one piece's net. Why: `geom` cannot call into
   `geom-brep`, and `NurbsCurve3::restricted` needs its own origin for
   each piece and a derivative's row that only `Interval` has, so it takes
   the first layer alone.
3. **The weight guard is `structure_positive` at every scalar.** At
   `Interval` it is the test `certainly_positive` makes, a certified
   enclosure whose lower end is above zero, and `certainly_positive` now
   calls it. Why: a net divided by an unchecked weight bounds nothing. So
   a reader of a net gets a refusal, never an empty net.
   **A constant weight is not restricted at all** (ruled 2027-01-02): a
   net whose weights are one constant hands it on, exactly and at every
   scalar. Built for any channel whose coefficients on the span are one
   plain constant (`pieces::one_constant`), which holds the whole net's
   and a run of equal weights inside a rational net alike. The reader it
   matters to is `rate.rs`'s `net_rate`, which differences the weights: a
   rounding there gave a flat coordinate of `1e6` a rate of `1.2e-9`.
4. **A window is cut as `span_stretches` cut it.** No piece of no width at
   an interior knot, one piece for a window that is one point, and none
   for a window that leaves the domain. Why: a piece of no width is a
   piece of the wrong span, and past the domain the span's polynomial is
   not the curve.

### The forks, as they stood

1. **Which step the generic recurrence keeps.** `x·(1 − α) + y·α`
   (exact at `α ∈ {0, 1}` at every scalar) or `x + (y − x)·α`. Either
   moves bits at the other's callers; the measurement owed is the
   sibling row's: widths at `section_bounds` and `derivative`'s cell
   rows, bits at the `f64` cover and pcurve readers. Or two homes with
   a stated reason (`span_row` reads derivative windows from a shifted
   first index, which `restrict_window`'s `Span` cannot name).
2. **Where the curve door lives and what it takes.** Move
   `net_stretches_over` into `geom_core::spline` as a public door taking
   each window end as its `f64` and its `T` value; `piece_nets` and
   `projected.rs` call it. `NurbsCurve3::restricted` needs a per-span
   origin and the derivative rows, so either the door takes an origin
   per stretch and grows a derivative row (a generic
   `restrict_derivative`, new code at the point scalars), or
   `restricted` stays a separate `Interval` body with that reason in its
   docs.
3. **What the door certifies of the weights at `Interval`.**
   `certainly_positive` (the documented one spelling of the
   dehomogenization licence) or `structure_positive` (the generic
   positivity, which `piece_nets` reads). The two are one test at
   `Interval`.
4. **Behaviour that moves under the curve fold even with forks 1 to 3
   settled:** `piece_nets` with a window end wider than a point visits
   spans outside the window's `f64` range, whose ends cross and refuse,
   so it answers `None` where `span_stretches` would answer pieces; and
   with its upper end on an interior knot it emits a zero-width piece that
   `span_stretches` does not.

PR (this sitting) changed one spelling: `NurbsCurve3::restricted`'s
inline weight guard is `certainly_positive` now, bit for bit.
