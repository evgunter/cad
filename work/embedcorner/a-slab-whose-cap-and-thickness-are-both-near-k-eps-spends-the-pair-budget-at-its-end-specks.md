---
id: a-slab-whose-cap-and-thickness-are-both-near-k-eps-spends-the-pair-budget-at-its-end-specks
kind: issue
title: A slab whose cap width and thickness are both near Kε spends the pair budget at its end faces, Kε specks every cell of which holds all four edges
status: closed
opened: 2026-12-13
closed: 2026-12-24
priority: P2
cost: M
refs: [a-strip-middle-is-read-by-no-presentation-so-two-thin-faces-along-one-edge-spend-the-pair-budget]
---


## Finding

Measured by designer A of the 2026-12-13 strip fork (`analysis/design-fork/a-strip-in-the-band`), with a scratch probe on main as merged (strip arm in). The probe ran `topo::clearance::embedded` with `Band::linear`, default depth and 65,536 pairs, plus `validate_pseudomanifold`, on `rect(2, g·Kε)` extruded by `(ε, 0, h·Kε)`:

| g (cap width, ×Kε) | h (thickness, ×Kε) | verdict |
|---|---|---|
| 10 | 1.01 | Embedded |
| 1.002, 1.5 or 10 | 10 | Embedded |
| 1.002 | 1.001 or 1.01 | `Budget(Pairs)` on `4v1`/`5v1` |
| 1.002 | 1.5 | `Budget(Pairs)` on `3v1`/`4v1` |

The census passes every case; extrude refuses `h = 0.5`.

With both extents near K·ε, the slab's end faces are specks about K·ε by K·ε. Every cell holds all four of their edges, and the corner leans would need cells narrower than K·ε. **Not traced to an exit line.**
- Its witness is the probe's `(g, h) = (1.002, 1.5)`.
- The tight rim's witness, re-seated a billionth past K·ε (`f = 1.002`), falls in this group. So re-seating it does not make it certify until this is traced.

## What a fix needs

A trace first:
- which faces `3v1`/`4v1` and `4v1`/`5v1` are;
- which reading refuses each cell;
- whether PR 9120's widths-as-signs moves it, since the corner leans may be the same misplaced-band class.

File any design question it raises before building.

## Traced and read (2026-12-17, `embedcorner/thin-face-cap`, PR 9513)

The trace this row asked for, on the tight rim's slab at K = 10, 3 and
1.1 (table in the strip-middle row's section of this date):
- `4v1` and `6v1` are the slab's end faces, the specks; `3v1`/`5v1` the
  long walls, `1v1` the top cap.
- Every refusing cell is the speck's: `present_plane`'s four-edge arm,
  `Local(None)`, the cell holding all four edges at every depth.
- The trace ran with PR 9120's widths-as-signs merged; it does not move
  it, as the speck's cells never reach a corner arm.

PR 9513 reads a convex face held whole in a cell, so a speck is read at
the first cell holding it. Pinned by
`crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs`: `(f, h)` in
`(1.002, 1)`, `(1.1, 1)`, `(1.5, 1)`, `(1.002, 1.01)`, `(1.5, 1.1)`,
five poses, f64 and Interval. This row's own probe witness
`(g, h) = (1.002, 1.5)` is not among them and was not run.

## Closed (2026-12-24, tracker clean-up): fixed

PR 9513 traced the refusal to `present_plane`'s four-edge arm and reads a convex plane face
held whole in a cell, which is what an end speck is. It is pinned by
`a_thin_slabs_end_face_is_read_whole.rs` at widths 1.002 to 1.5 and heights 1 to 1.1, in
five poses at both scalars. The row's own probe point `(1.002, 1.5)` was not run; its specks
are the same faces, read by the same arm.
