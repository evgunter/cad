---
id: a-plate-rod-slab-unions-volume-reads-1-3e-7-off-its-closed-form-since-widest-first
kind: issue
title: A plate-rod-slab union's measured volume reads 1.32e-7 off its closed form since PR 7884 (widest first), 7.5e-9 before; one fold order only
status: closed
opened: 2026-12-02
closed: 2026-12-14
priority: P1
cost: M
refs: [the-one-cell-lanes-spend-by-how-their-surface-is-cut]
pr: 9323
branch: quad/slab-volume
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

## Closed

A test out of contract, not a kernel defect. The certificate is
honest, and the kernel answers what the rows asked.

**What the rows asked.** They read the volume at
`pinned_resolution` (1.024e-6 m of mean boundary displacement over
the whole surface, `[tolerance.measure]`) and compared the midpoint
with a 1e-7 window. That resolution promises a volume bracket of
about `res · A / 3`, roughly 1.8e-5 over this body's ~52 m², so the
window asked about 180 times what the question bought. Before
PR 7884 every face met the resolution on its own, and the curved
wall was refined past it; the 7.5e-9 was that surplus, not a promise.

**Measured** on origin/main a41ea9fd6c, the first row's slab, the
default ε, `pinned_resolution` within `KERNEL_QUESTION_WORK`:

| order | volume | off the closed form | volume_pad | stop |
|---|---|---|---|---|
| plate, rod, slab | 17.319065418384486 | -1.27e-7 | 8.16e-6 | Met |
| rod, slab, plate | 17.319065538625665 | -7.2e-9 | 1.01e-6 | Met |
| slab, rod, plate | 17.319065538625665 | -7.2e-9 | 1.01e-6 | Met |

The pad holds the miss 64 times over. The whole-surface width is
`3 · 8.16e-6 / 52 ≈ 4.7e-7 ≤ 1.024e-6`, so the stop is Met at round
0 in every order and the walk refines nothing.

**Which face, and why one order.** The only quadrature faces are the
rod wall's two pieces (area 1.306 and a 0.0173 sliver). In the
"plate, rod, slab" order the large piece is bounded by 6 edges and
the sliver by 2; in the other orders by 7 and 3. Round 0 lays a fixed
number of pieces per trim edge, so the large piece reads 288 work
units at round 0 instead of 336, with a flux pad of 2.39e-5 instead
of 2.97e-6, eight times wider. That is
`the-one-cell-lanes-spend-by-how-their-surface-is-cut`, whose row
now carries this case.

**The closed form is right.** Asked finer, "plate, rod, slab" reads
-6.1e-9 off it at a resolution of 1e-7 (pad 1.16e-6), and every order
reads the same value, -3.8e-10 off it, at 1e-8 (pad 1.45e-7).

**The filed number drifted.** The pins matched "17.3190654136" (the
nightly on df8b29aa passed both); on a41ea9fd6c the order reads
17.3190654184, 4.7e-9 higher, so the first row's pin no longer
matched its stop.

**The fix.** `[tolerance.measure]` says a consumer that compares the
result passes that comparison as its predicate. Both rows now ask
`Settle::Contains` of the closed form, within `2·K·ε` of boundary
displacement over the body's area (the nearest claim the funnel
decides, as `sweep`'s `curved_trims_build_at_their_volumes` asks it),
and assert that it settles true in every fold order. The pins are
unwrapped. A ±1e-7 claim is inside the band at ε = 1e-9
(`1e-7 / 52 ≈ 1.9e-9 m` against `K·ε = 1e-8 m`), so no budget
settles it.
