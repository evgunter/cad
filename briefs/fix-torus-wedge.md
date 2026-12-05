# EMBEDCHART — a torus corner of two wall arcs on one side of its column, read as a run over u (implementer brief)

Unit row: `work/embedchart/a-torus-corner-of-two-wall-arcs-leaving-one-side-of-its-column-reads-no-run.md`
(P1, cost M). Read the whole row first, including the 2026-12-03 note.

- **Branch**: `embedchart/torus-wedge`, from main `f194ee372aff14cc6b7af44b0c6909b93ea07fba`.
- **Review tier: dual.** It is a new presentation of a torus corner.

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds.

## The problem

Two transverse wall images through a torus vertex V cut a disc about V
into four sectors. The side sectors are one run over v
(`present_walls`, `Reading::Walls`). The top and bottom sectors are a
**wedge**: both arcs leave V on one side of V's v column. A wedge is no
graph over v, and `present_walls` types it `Structural` at V. Near V
it is a graph over u, one arc on each side of V's u, wherever both
arcs are monotone in u there. A wall image's
`u = u0 + κ·atan2(f(t), d)` turns only at `t = 0, π`.

The fat corner bar (`germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body`):
184 of its 240 refused asks end at this return. Two things stand in the
way:
1. `reading` sends every wall/wall corner to `Reading::Walls` before
   `curve_onward` is asked;
2. `curve_onward`'s scope is `periodic_axes(s) == [false; 2]`.

## What to build (trace first, then decide within this shape)

- Trace one bar ask to the `Structural` return on main and confirm the
  row's account.
- Read the wedge as a run over u. Take each arc's parameters over the u
  columns from pieces decided monotone (`monotone_run`, `narrowed`),
  as `graph_read` reads a harmonic curve. The onward step is a curve
  run on from V, so reuse `curve_onward` (EMBEDCORNER's, PR 8028)
  rather than writing a second one:
  - widen its scope to a torus's wall images where the sound argument
    holds (the u-copy and periodic reading: one copy, `apart`);
  - let `reading` offer a wedge to it in place of typing it
    `Structural`.
- Where an arc is not decided monotone in u over the cell (near
  `t = 0, π`), keep `Structural` and give the reason.
- If the right reading turns out to be a design fork (for example,
  widening `curve_onward` changes what EMBEDCORNER's plane corner
  certifies), stop and report it with the options. Do not choose.

## Witnesses

- The fat corner bar: refused asks before and after, from the census
  door (`TMP_GATE` hooks on `embedchart/torus-wall-corner-measure`;
  take harness, not code).
- The tour walk, which must be identical.
- No move from `Crosses` or a pinned refusal to `Embedded`
  without a trace.
- A mutant row: a wedge read with one arc's monotone check dropped
  must go red.

## Fence and couplings

- Live on this track: the grid-on-line design pair, which may later
  touch `on_cell_side`/`within_touch` and the walk's grid. You should
  not need either.
- `injective.rs` is shared (EMBEDCORNER's `curve_onward`,
  `graph_of`). Note couplings in the PR.
- Not `a-run-turning-square-at-its-vertex-is-signed-by-no-separator`
  (a separator design).
- Not `a-curved-cell-is-typed-structural-where-one-column-is-and-the-other-is-local`.

## Done

The common brief's "What must hold" and "Report", plus before and after
on the bar, the mutant red, and the sweep for other `Structural`
returns a wedge-shaped corner reaches.
