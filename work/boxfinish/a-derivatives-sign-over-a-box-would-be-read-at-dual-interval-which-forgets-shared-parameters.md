---
id: a-derivatives-sign-over-a-box-would-be-read-at-dual-interval-which-forgets-shared-parameters
kind: issue
title: A derivative's sign over a box is specified as a Dual<Interval> enclosure, which forgets shared parameters as any interval over a box does
status: open
opened: 2026-12-06
priority: P2
cost: M
design: true
---


By reading; nothing measured. Asked for by the designers who weighed
`an-interval-over-a-box-covers-far-more-than-the-configurations-a-document-reaches`.

`editor_core::clearance::MonotoneOracle` answers the sign of `∂d/∂p`
over a whole leaf, and its doc says what earns a `Some`: "a
sign-definite `Dual<Interval>` enclosure of `∂d/∂pᵢ` composed with the
leaf's box". The shipped implementor is `NoTangents`, so nothing
reads such an enclosure today.

A `Dual<Interval>` over a box is an interval over a box in both its
channels: the derivative is computed operation by operation and
treats two quantities that move with one parameter as unrelated, the
loss PR 7852 names for values. Over a parameter box a value is its
expression (ERROR-DESIGN E12), and a derivative's sign over a box is
a read: it would be taken on an enclosure of the derivative's
expression, not on a tangent carried through plain intervals.

**Owed**, before the seed door the oracle's doc waits for is built:
say what the oracle reads (the derivative of the value's expression,
enclosed over the box), re-word the doc's `Dual<Interval>` sentence
with it, and measure on one fixture how often the `Dual<Interval>`
reading is sign-definite where the expression's is. `Dual<Interval>`
at a point (`AxisScalar for Dual<T>` at zero width) is not this row.

## Measured (2026-12-06, `boxfinish/plain-box-lane`): `Dual<Interval>` over a box of width no longer builds

Once `AxisScalar` for `Interval` binds a span of no width alone (PR
7852's decision, built on `boxfinish/plain-box-lane`), `Dual<Interval>`
over a span of width does not build. A dual run is bound to a build of
record at its base scalar (DUAL-DESIGN DL3; `editor-core`'s
`eval::BoundToRecord`, `type Record = B`;
`test_support::evaluate_bound` builds `evaluate::<T::Record>` over
`EvalOptions::of_record()`), and that record is a plain-`Interval`
evaluation over the same box, certified at `Interval` alone: the state
PR 7852 retired. Measured before the dual's own door was changed:
every node of `m10_4_seed`'s `seed_and_box_compose_exactly_at_dual_interval`
refused `RecordMispaired(NotABuild)` ("the build of record refused
before building anything"). The branch then states it at the type:
`AxisScalar` for `Dual<T>` binds what `T` binds, so over a width every
node refuses at the axis door naming `Dual<Interval>`
(`m10_4_seed`'s `a_dual_interval_over_a_box_of_width_refuses_at_its_axis_door`);
its zero-width role is kept (`seed_and_box_compose_exactly_at_dual_interval`,
re-cut to a box of no width).

**Three ways of keeping it, each a design change** (not that unit's
to pick; the BOXFINISH orchestrator's ruling, 2026-12-06):
- the record stays a plain-`Interval` build over the box, for this
  one consumer: the retired state kept alive, certified at `Interval`
  alone (E6);
- the record becomes a `Sym<Interval>` build: a cross-scalar record
  whose bits differ from the dual's value channel wherever the
  structural question chose a closed spelling (measured on
  `boxfinish/plain-box-lane`: a profile line's director), so DL3's "the
  record validated the same bits" no longer holds;
- `Interval` carries a width only while building a dual's record: a
  mode for one consumer.

**Who builds it today**: no shipped code. Tests only:
`m10_4_seed`'s composition row (re-cut) and `m10_3_r2_probes_interval`'s
axis row at `Dual<Interval>` (`<Dual<Interval> as AxisScalar>::axis(-1, 1)`).
Unbuilt plans that name it: `editor_core::clearance::MonotoneOracle`'s
doc (this row) and `work/encl/contribution-bounds-via-dual-interval.md`
(E5 contribution bounds read off a `Dual<Interval>` pass over a
certified leaf).

**Doc sentences that name a build which now refuses**, by clause, left
as they are (what replaces them goes to Ev):
- ERROR-DESIGN §0 (term hygiene): "certified = interval (or
  `Dual<Interval>`) containment-true";
- ERROR-DESIGN E4, "Certified tier": "`Dual<Interval>` over a leaf
  yields derivative enclosures … consumed for E7's monotonicity
  pruning and E5's contribution bounds";
- ERROR-DESIGN E7, "Duals as pruning only": "over a leaf, a
  sign-definite `Dual<Interval>` enclosure of ∂d/∂pᵢ";
- ERROR-DESIGN E9, the addendum: "in `Dual<Interval>` work, …";
- DUAL-DESIGN's scope paragraph: "derivative enclosures for E7
  monotonicity pruning and E5 contribution bounds (`Dual<Interval>`)",
  "E4's certified tier consumes `Dual<Interval>` enclosures";
- DUAL-DESIGN DL3's pairing paragraph: "`Dual<Interval>`'s values are a
  box no `f64` anchor holds".

