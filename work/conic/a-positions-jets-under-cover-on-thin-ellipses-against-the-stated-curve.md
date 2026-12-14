---
id: a-positions-jets-under-cover-on-thin-ellipses-against-the-stated-curve
kind: issue
title: A position's height and squared-distance jets under-cover their bound by up to 2x on thin ellipses (b/a 1e-3) against the stated curve
status: open
opened: 2026-12-14
priority: P2
cost: M
---


Filed by `conic/anchor` (PR 9159), from review r2 (MAJOR-2) and its
re-run on the fix pass's head (`conic/polynomial` 14420e17d8 merged).

`ConicPoly::jet_at` on `Position::height` and
`Position::squared_distance` (`crates/geom/src/curves/conic/polynomial.rs`)
against a 50-digit oracle of the stated curve (r2's `eval.rs` with
`JETS=1` and `jets_oracle.py`, branch `conic/review-9159-r2`,
`analysis/conic/review-9159-r2/`): 2,304 arc-held ellipses, b/a in
{0.37, 1e-3, 2.7}, a 1 to 1e6, |A| to 4.6e10, 12 phases, 322,560 jet
entries.

- Squared distance: worst 1.46 (F), 1.53 (F′), 1.73 (F″), 1.26 (F‴) of
  the bound, all at b/a = 1e-3: at phases ±π/2 (F to F‴), and F″ at
  θ₀ = 0 (the base's). The same with the turn's rounding charged or not
  (the turn is exact at a vertex and charged off one), so the turn is
  not the cause.
- Height: none on the head before 14420e17d8 (worst 0.87); after it,
  worst 1.03 (F), 1.75 (F′), 1.99 (F″), 1.43 (F‴), b/a = 1e-3, at every
  phase, θ₀ = 0 included, where the anchor's turn is the identity.
- Every miss at b/a 0.37 and 2.7 is under 0.7 of the bound.

"An under-bound here reads an extreme as decided when it is not." Cause
not isolated.

## What is owed

Find the uncharged rounding (the thin ellipse's `b·(v·n)` against
`a·(u·n)` in a pair's sum, or a product's charge relative to a
cancelled value), charge it, and pin the probe's thin, general-phase
case as a row.
