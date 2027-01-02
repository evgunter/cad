---
id: a-direction-told-by-its-cosine-is-not-followed-close-to-its-line
kind: issue
title: A direction told by its cosine is followed slowly near the line, and not at all within about 0.02° of it
status: open
opened: 2026-12-26
priority: P2
cost: M
---

`geom_core::homotopy` follows a point fixed by `y = v₀` and
`x/√(x² + y²) = v₁`. With `v₀` halved (release build, a shared box):

| Off the line | Pieces | Time |
|---|---|---|
| 1° | 534 | 10 ms |
| 0.2° | 4,490 | 80 ms |
| 0.05° | 27,950 | 520 ms |
| 0.02° | none: `Stopped` at the witness, `Unclear` | |

At an angle `θ` the cosine's derivative along the line is about `θ²` of
the terms that it is worked out from, `1/l − x²/l³`. Both the rounding of
those terms and their remainders over a piece
(`crates/geom-core/src/homotopy/tape.rs`, `Step::Quotient`) are measured
against that, so a piece is about `θ²` long.

`a_cosine_is_followed_close_to_its_line` in
`crates/geom-core/tests/homotopy.rs` holds the case at 0.2°.

## What would cure it

- A relation that never says a direction by its cosine alone: the cross
  product with the line's direction moves by `θ` and not by `θ²`. This is
  for whoever turns relations into equations.
- Or one operation for `x/√(x² + y²)`, whose derivative is worked out as
  `y²/l³` without cancelling.

## Done when

A point 0.01° off a line, placed by the relations that a sketch has,
follows an edit in a number of pieces like that of any other sketch.
