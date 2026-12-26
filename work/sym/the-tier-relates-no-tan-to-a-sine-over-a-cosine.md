---
id: the-tier-relates-no-tan-to-a-sine-over-a-cosine
kind: issue
title: The symbolic tier relates no tan(a) to sin(a)/cos(a), so a leaning extrude slid by depth * tan(a) is tangent and unproven
status: open
opened: 2026-12-24
priority: P3
cost: M
refs: [rule-d-leaves-tan-of-atan-opaque-and-the-cap-apex-mints-it]
---

## What is shown

A boss is traced on a cylinder's wall, on that wall's frame spun about its
own x by a variable `a`. Its depth is a variable `h`, and its far end is
slid back along y so that it runs along the cylinder again. The two
spellings of that slide are one value, and only one of them proves its
tangency by the extrude's heading (`swept_along`,
`crates/editor-core/src/coincide/replay.rs`):

- `h * sin(a) / cos(a)` proves;
- `h * tan(a)` does not.

This was run once by hand (PR 10389), as a variant of
`a_leaning_extrude::a_wall_that_leans_back_along_its_traced_face_proves_by_its_heading`
(`crates/editor-core/tests/a_leaning_extrude.rs`), and no row holds it.
The residual of the second was not rendered.

## Why

BY INSPECTION: `SymOp::Tan` mints an atom of its own
(`crates/geom-core/src/sym.rs`, the arm that ends in `atom1`), and folds
only at zero (`unary_at_zero`) and at a rational multiple of π
(`trig_at_rational_pi`). The spun frame carries `sin(a)` and `cos(a)`, and
nothing relates the three.

`depth * tan(lean)` is how a lean by an angle is naturally written, so
this is the spelling a user meets first.

## What a fix would be

Form `tan` of a form as the quotient of its sine and cosine atoms. Not
measured: what it costs the documents that hold a `tan` today, and the
pole, where the cosine's form vanishes inside a box. The closed row in
`refs` met the same atom at `tan(q·atan X)`, and was closed by respelling
its caller.
