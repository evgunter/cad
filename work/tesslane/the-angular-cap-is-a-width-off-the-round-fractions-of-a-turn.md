---
id: the-angular-cap-is-a-width-off-the-round-fractions-of-a-turn
kind: unit
title: the angular cap is a width off the round fractions of a turn, applied once where a window is counted
status: open
opened: 2026-12-07
priority: P1
cost: M
design: true
pr: 8683
branch: tesslane/ev-angular-cap
---


## What

`sizing::MAX_ANGULAR_STEP` is π/4, exactly an eighth of a turn, and it is applied inside the step functions (`cap_angular`, and `sagitta_step`'s vacuous branch). Wherever δ is large against the radius the cap is the step, and a quarter, a half or a whole turn is then a whole number of steps: `ceil_count` is asked for the ceiling of exactly 2, 4 or 8, and the last bit of how the window was read decides between n and n + 1 pieces.

Measured, each a window of two capped steps:

- **An edge** (`a-quarter-arcs-chord-count-sits-on-the-capped-steps-ceiling-edge`, 2026-11-23): two builds of one fillet slit store π/2 and π/2 + 5 ulp; the second chords 3 where 2 serve.
- **A face's rows, one way** (`rectangle-faces-move-to-the-chart-lane`'s table): on 7 fillet quarter-bands the curved lane's window reads a quarter turn plus 5.6e-14 and lays 3 rows; the stored lift reads π/2 exactly and lays 2.
- **A face's rows, the other way** (unit 6's review, 2026-12-07, through the public doors): on the hemisphere of `union(block 4×4×1, ball_poled_z(0.5, (2, 2, 1)))` the chart lane's window in v reads (−2.2e-16, π/2), `(v1 − v0)/(π/4) = 2.0000000000000004`, three cells where the curved lane laid two: the sphere face takes 40 triangles where it took 26, at every δ from 0.1 to 3. Both meshes are closed, wound and within δ.

No read of a window is exact on every body: the rounding belongs to whoever built the body (1 ulp on the boolean's equator, 5 on the fillet slit, about 250 on the retired chart inversion). A step solved from δ varies continuously and meets a whole-multiple window only by coincidence. The cap is the one step that is a constant, and it was typed at the fraction of a turn that bodies are built in.

## The final state

Two designers weighed it (2026-12-07) and agree; the page's text is Ev's (`[ev]` PR, this branch).

- **The value.** `PIECES_PER_TURN` (N = 8) and `MAX_ANGULAR_STEP = turn·(N + 1)/N²`, 9π/32, written as derived. With x = (turn/N)/cap in ((N − 1)/N, 1), a window of k Nths of a turn sits k(1 − x) pieces under its count's edge and 1 − k(1 − x) over the edge below; balancing the tightest of each, 1 − x = N·x − (N − 1), gives x = N/(N + 1) and every margin at least 1/(N + 1) of a piece.
- **The rounding.** The ceiling, as every other count: only an upper bound on a piece's width survives a rim being split into edges (the sum of the ceilings is at least the ceiling of the sum), so a closed rim keeps at least eight chords however it is divided.
- **Where it is applied.** Once, where an angular window is counted (`turn_count(span, h)`: `ceil_count`'s refusals first, then the ceiling over the lesser of `h` and the cap). `cap_angular` goes. `sagitta_step`, `ellipse_step`, `spiric_step`, `sphere_grid_steps` and `chart_table::lattice_steps` return theorem steps only; a vacuous one is `+∞`, and a NaN reaches `ceil_count` and refuses typed. Every angular count goes through it: the sphere, torus and spindle rows, the column count, the circle, ellipse and spiric chord counts, `chords::tighten`. NURBS counts keep `ceil_count`.
- **What reads a capped step as a width reads the realized cell instead.** The cone's row step (`lever * hu`) must: with `hu = +∞` its `widest` is a NaN.
- **What goes.** `torus_grid_steps`' capped-regime paragraph and its pin (`torus_cap_regime_is_sagitta_capped`), and every "capped at π/4" sentence (`chords.rs`'s module doc, `repeat_columns`' doc, `correction::first_guess_target`'s doc, the viewer's `scene.rs` prose).

No ε is read and no slack enters a count. `[tolerance.chordal]` is unchanged.

## Acceptance

- A quarter, a half and a whole turn take 2, 4 and 8 pieces whether the window reads the fraction exactly or a rounding either side of it: rows, columns and chords alike, pinned on windows a few ulps and 1e-9 either side.
- The hemisphere above takes 26 triangles; the fillet slit's two builds chord alike; the 7 fillet quarter-bands keep 2 rows.
- `cert.rs`'s bounds are read for a premise on angular width (pieces reach 50.625° where they reached 45°), and the PR says what was found.
- Every count and golden that moves is named with its cause. A capped arc between 45° and 50.625° takes one piece fewer; steps that were capped while their theorem was live become theorem-sized; cone lattices move with the realized column width.
- It closes `a-quarter-arcs-chord-count-sits-on-the-capped-steps-ceiling-edge`.

**Not this unit:** `trimmed::reach_graded`'s quarter-turn threshold (`a-cone-faces-row-grading-turns-on-a-quarter-turn-window-read-to-its-last-bit`); whether 8 pieces a turn is the right density.

## Tier

Letter M. **Single review, FULL, on Fable 5.2**: the count rule is unchanged and the value's derivation can be read and believed, but the step functions' vacuous and NaN branches change hands and the change moves bytes under every curved arm, so the claims are worth falsifying.
