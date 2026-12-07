---
id: the-angular-cap-is-a-width-off-the-round-fractions-of-a-turn
kind: unit
title: the angular cap is a width off the round fractions of a turn, applied once where a window is counted
status: dispatched
opened: 2026-12-07
priority: P2
cost: M
pr: 8683
branch: tesslane/ev-angular-cap
---


## What

`sizing::MAX_ANGULAR_STEP` is π/4, exactly an eighth of a turn, and it is applied inside the step functions (`cap_angular`, and `sagitta_step`'s vacuous branch). Wherever δ is large against the radius the cap is the step, and a quarter, a half or a whole turn is then a whole number of steps: `ceil_count` is asked for the ceiling of exactly 2, 4 or 8, and the window's last bit decides between n and n + 1 pieces.

Measured, each a window of two capped steps:

- **A stored span** (`a-quarter-arcs-chord-count-sits-on-the-capped-steps-ceiling-edge`, 2026-11-23): two builds of one fillet slit store edge spans of π/2 and π/2 + 5 ulp; the second chords 3 where 2 serve, and the face beside it lays 2 rows. The span is the carrier's parameter interval, which the builder computed: no reader can make it exact.
- **A read** (`rectangle-faces-move-to-the-chart-lane`'s table): on 7 fillet quarter-bands the curved lane's window, inverted from carrier points, reads a quarter turn plus 5.6e-14 and lays 3 rows; the stored lift reads π/2 exactly and lays 2.

**Not evidence for this unit:** the hemisphere of `union(block 4×4×1, ball_poled_z(0.5, (2, 2, 1)))`, 40 sphere triangles on unit 6's frozen head against 26, which first raised the question. Its window of (−2.2e-16, π/2) is the chart lane's own read: the body stores the rim's line exactly and `Lift::joint_point` answers the corners exactly, while `trimmed`'s polygon evaluates each image at its ends. That is a second place for a joint's chart point (DESIGN `[one-way.places]`) and is fixed in unit 6. This unit is still owed after it: a window the kernel computes rather than holds (a stored span, a solved section, an image that holds no line) carries its builder's rounding, and the cap is the one step that is a constant, typed at the fraction of a turn that bodies are built in. A step solved from δ varies continuously and meets a whole-multiple window only by coincidence.

## The final state

Two designers weighed it (2026-12-07) and agree. Ev took the page's text as proposed (PR 8683, 2026-12-07: "merging now and then looking to decrease N sounds good!"); N stays 8 here and `how-few-pieces-a-turn-the-angular-cap-can-allow` carries the rest.

- **The value.** `PIECES_PER_TURN` (N = 8) and `MAX_ANGULAR_STEP = turn·(N + 1)/N²`, 9π/32, written as derived. With x = (turn/N)/cap in ((N − 1)/N, 1), a window of k Nths of a turn sits k(1 − x) pieces under its count's edge and 1 − k(1 − x) over the edge below; balancing the tightest of each, 1 − x = N·x − (N − 1), gives x = N/(N + 1) and every margin at least 1/(N + 1) of a piece.
- **The rounding.** The ceiling, as every other count: only an upper bound on a piece's width survives a rim being split into edges (the sum of the ceilings is at least the ceiling of the sum), so a closed rim keeps at least eight chords however it is divided.
- **Where it is applied.** Once, where an angular window is counted (`turn_count(span, h)`: `ceil_count`'s refusals first, then the ceiling over the lesser of `h` and the cap). `cap_angular` goes. `sagitta_step`, `ellipse_step`, `spiric_step`, `sphere_grid_steps` and `chart_table::lattice_steps` return theorem steps only; a vacuous one is `+∞`, and a NaN reaches `ceil_count` and refuses typed. Every angular count goes through it: the sphere, torus and spindle rows, the column count, the circle, ellipse and spiric chord counts, `chords::tighten`. NURBS counts keep `ceil_count`.
- **The widest piece has one home.** One function in `sizing` answers the widest a piece of an angular window can be at a theorem step `h` (the lesser of `h` and the cap); `turn_count` divides by it and the cone's row step reads it, as it reads the capped step today, so a vacuous `hu` gives no NaN and no other site names the cap. Not the realized column: measured on `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice`, a row step off the realized column takes one half from 554 triangles to 688 with no bound moved, and up to twice the rows in general, where `[mesh.sizing]` asks for the coarsest mesh the promises allow (ruled, 2026-12-07; both designers' notes had the realized column, as the way round the NaN).
- **What goes.** `torus_grid_steps`' capped-regime paragraph and its pin (`torus_cap_regime_is_sagitta_capped`), and every "capped at π/4" sentence (`chords.rs`'s module doc, `repeat_columns`' doc, `correction::first_guess_target`'s doc, the viewer's `scene.rs` prose).

No ε is read and no slack enters a count. `[tolerance.chordal]` is unchanged.

## Acceptance

- A quarter, a half and a whole turn take 2, 4 and 8 pieces whether the window reads the fraction exactly or a rounding either side of it: rows, columns and chords alike, pinned on windows a few ulps and 1e-9 either side.
- The fillet slit's two builds chord alike, and its edge and the face beside it agree (2 and 2); the 7 fillet quarter-bands keep 2 rows.
- `cert.rs`'s bounds are read for a premise on angular width (pieces reach 50.625° where they reached 45°), and the PR says what was found.
- Every count and golden that moves is named with its cause. A capped arc between 45° and 50.625° takes one piece fewer; steps that were capped while their theorem was live become theorem-sized; a cone lattice moves only where its column step was capped at π/4.
- It closes `a-quarter-arcs-chord-count-sits-on-the-capped-steps-ceiling-edge`.

**Order:** after unit 6's corner read is fixed and its table re-measured, so that a moved cap does not hide that defect on the bodies that showed it; any lane comparison is taken with the cap moved on both sides.

**Not this unit:** the chart lane's corner read (unit 6); `trimmed::reach_graded`'s quarter-turn threshold (`a-cone-faces-row-grading-turns-on-a-quarter-turn-window-read-to-its-last-bit`); whether 8 pieces a turn is the right density (`how-few-pieces-a-turn-the-angular-cap-can-allow`).

## Tier

Letter M. **Single review, FULL, on Fable 5.2**: the count rule is unchanged and the value's derivation can be read and believed, but the step functions' vacuous and NaN branches change hands and the change moves bytes under every curved arm, so the claims are worth falsifying.
