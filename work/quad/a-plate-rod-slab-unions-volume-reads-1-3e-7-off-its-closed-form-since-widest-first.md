---
id: a-plate-rod-slab-unions-volume-reads-1-3e-7-off-its-closed-form-since-widest-first
kind: issue
title: A plate-rod-slab union's measured volume reads 1.32e-7 off its closed form since PR 7884 (widest first), 7.5e-9 before; one fold order only
status: open
opened: 2026-12-02
priority: P1
cost: M
---


Filed by GREEN (`green/slab-pins`, 2026-12-02), closing GREEN's main-red
rows on the same two tests
(`work/green/main-red-two-union-fold-slab-rows-read-a-volume-off-their-pin-since-the-widest-first-merge.md`).

## Measured

`crates/editor-core/tests/union_fold_face_face_touch.rs`'s two slab
rows measure the union's volume with `topo::test_support::pinned_volume`
within `1e-7_f64.max(100.0 * Tol::witness().eps())`:

- `a_slab_across_the_line_leaves_the_touch_on_its_pieces`, order
  "plate, rod, slab": **17.319065413655043**;
- `a_slab_across_the_whole_face_pairs_each_piece_with_its_own_side`:
  order "plate, rod, slab" **18.889065413655043**, order "rod, slab,
  plate" **18.88906553832597**.

Same numbers on the hosted runner (PR 7659's `test (app)`, job
142410693360, slow set at the default ε) and on three lanes' boxes. At
ε 1e-12 the first row passes on the nightly (run 46817639255, job
143290860257); at 1e-6 the window is 1e-4.

First bad merge, bisected `--first-parent` on main by ONEHOME's lane:
`93f574113e` (PR 7884, `quad/widest-first`). Good at `aca4416afc`.

## The closed form

Plate `[-2,2]² × [0,1]` (16), rod `x² + (y-2.5)² ≤ 0.25`, `z ∈ [0,1]`
(π/4, touching the plate along a line, no shared volume), slab
`(-1, 2, 0.7) + s·(1,0,0) + t·(0,0.8,0.6) + w·(0,-0.6,0.8)`,
`s ∈ [0,2]`, `t ∈ [-1,1.5]`, `w ∈ [0,0.2]` (1.0; the second row's slab
is `s ∈ [0,6]` from x = -3, 3.0). The frame is `axes_at`'s
(`crates/editor-core/src/test_support.rs`, `z = x × y`). Every
cross-section at fixed x is the same rotated rectangle, so

- slab ∩ plate: (x-length inside the plate) × 0.215, the rectangle
  clipped to `y ≤ 2` (`t ≤ 0.75 w`, binding over the whole `w` range);
- slab ∩ rod: ∫ over x ∈ [-0.5, 0.5] of the rectangle's area inside
  `|y - 2.5| ≤ √(0.25 - x²)`, `0 ≤ z ≤ 1` (piecewise quadratic in that
  half-width): **0.036332617555440**, by Gauss-Legendre with breakpoints
  at the rectangle's vertices under x = 0.5 sin θ, agreeing with a
  400 000-point midpoint rule to 1e-16.

So the first row's union is **17.319065545842** (16 + π/4 + 1 - 2·0.215
- 0.0363326…) and the second's **18.889065545842** (16 + π/4 + 3
- 4·0.215 - 0.0363326…).

## The move is away from it

| reading | volume | its closed form | off it |
|---|---|---|---|
| before PR 7884, every order (the first row's pin) | 17.31906553833 | 17.319065545842 | -7.5e-9 |
| after, second row, order "rod, slab, plate" | 18.88906553832597 | 18.889065545842 | -7.5e-9 |
| after, first row, order "plate, rod, slab" | 17.319065413655043 | 17.319065545842 | **-1.32e-7** |
| after, second row, order "plate, rod, slab" | 18.889065413655043 | 18.889065545842 | **-1.32e-7** |

PR 7884 left one fold order's measure where it was and moved the other
seventeen times further from the closed form, past the rows' window.
That is a lost digit of the volume measure on a planar-cut cylinder
(the slab's faces cut the rod's wall in ellipse arcs), so the rows are
not re-pinned at the new value.

## Held

Both rows are held by `test_utils::pinned_red::row` at ε 1e-9, pinned
to stop on the volumes above and citing this row, so main is green and
the pins go red the day the measure comes back inside the window; then
unwrap them.

## What is owed

Find which of PR 7884's changes (one budget per question, widest first
across knot-span cells) spends too little on this body's curved faces
in the "plate, rod, slab" order, bring its volume back within 1e-7 of
17.319065545842, and remove the two pins.
