---
id: a-formula-divides-by-a-plain-number-only
kind: issue
title: A formula divides by a plain number only, so an arc's radius cannot be written as its length over its angle
status: open
opened: 2026-12-26
priority: P3
cost: M
---

Found by DEMOS writing the teapot's spout (`demos/tour/src/teapot.rs`, `spout_loft`).

The spout runs along an arc of a stated length, bent by a variable. Its
sections are turned about the arc's centre, so the document needs the
radius, `spout_length / spout_bend`: a length over an angle. The formula
rules refuse it (`crates/editor-core/src/expr.rs`, `DivNeedsScalarDivisor`),
as they refuse a length over a length.

So the scene declares the radius as a variable of its own, and an edit of
the bend makes the spout longer, where the author would have the length
stay.

The refusal is by design: `expr.rs`'s module docs say that ratios are
refused in the first version, that a test pins it, and that allowing them
later breaks nothing. This row is a scene that wants it.

**Done when** the scene declares the spout's length and its bend, and the
radius is a formula of the two.
