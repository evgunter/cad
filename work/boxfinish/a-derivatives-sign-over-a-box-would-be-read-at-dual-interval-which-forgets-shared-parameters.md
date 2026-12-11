---
id: a-derivatives-sign-over-a-box-would-be-read-at-dual-interval-which-forgets-shared-parameters
kind: issue
title: A derivative's sign over a box is specified as a Dual<Interval> enclosure, which forgets shared parameters as any interval over a box does
status: open
opened: 2026-12-06
priority: P2
cost: M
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
