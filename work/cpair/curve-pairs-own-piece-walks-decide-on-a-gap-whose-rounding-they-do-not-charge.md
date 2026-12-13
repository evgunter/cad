---
id: curve-pairs-own-piece-walks-decide-on-a-gap-whose-rounding-they-do-not-charge
kind: issue
title: curve_pair's own piece walks and three conic-point readings decide on distances without charging the points' rounding, which at a far conic is many times the band
status: open
opened: 2026-12-13
---


Filed by CONIC's `conic/far-touch` lane, from its sweep.

## Finding

`Curve3::point_walk` (`crates/geom/src/curves/on_carrier.rs`) hands each piece's `gap`, the distance from the walk's point to the carrier's point at the piece's middle, as computed. On a conic held far from the origin that point rounds at the conic's own digits: the first-order bound (`Conic::running_point`) is about 7·u·far on a centre-held ellipse and 19·u·far on an arc-held one, 7.5e-10 m and 2.1e-9 m at far 1e6. That is many times the band at ε 1e-12.

`conic/far-touch` made `Curve3::clear_of` / `clear_by` (`walk_kept`) charge it. Each piece read now carries `PieceRead::rounding` (`Curve3::eval_rounding` at the middle, plus the distance's own short chain). Measured before that fix: `Span::clear_by` read a far conic clear of a point evaluated on itself in 25–50% of probes at ε 1e-12 and far ≥ 1e5.

Three of `curve_pair`'s own walks still decide on the gap uncharged:

- `Span::pieces_near` (`crates/geom-brep/src/curve_pair/span.rs`): `positive("curve_pair_window_clear", p.gap - p.reach - reach)` settles a piece as clear of the cover's ball.
- `pose::window` (`crates/geom-brep/src/curve_pair/pose/window.rs`, the `point_walk` reading `positive(row, p.gap - p.reach - reach - z)`), and its `near` reading on the same gap.
- `walk.rs` (`crates/geom-brep/src/curve_pair/walk.rs`, the `point_walk` deciding on `p.gap - p.reach`).

Each one, on a far conic, can settle a piece the carrier actually reaches. None was measured, but they are the same shape as the walk this lane fixed.

The same lane's second sweep found three more decisions in `crates/geom-brep/src/curve_pair/pose.rs` that read points evaluated on a conic, uncharged for that rounding:

- `reflected`: `ringed_by([j.point], k.point_at(mirror), band)` decides `curve_pair_meet_same` on two computed points' distance.
- `owed`'s two roots: `Margin::norm3(k.point_at(roots[0]) - k.point_at(roots[1]))` decides the roots' gap.
- the conic–conic window's `residual`: `level_clearance(kb.level_at(ka.point_at(θ)), small)` reads `b`'s level at `a`'s computed point. This one is coupled with CONIC's `conic/level-jet` (`work/conic/the-windows-level-jet-is-read-exact-where-its-rounding-grows-with-the-aspect.md`), which re-poses that window's level as a length. Whichever lands second charges the point.

`Curve3::eval_rounding` (`crates/geom/src/curves/on_carrier.rs`) bounds each such point's rounding.

## Settles when

Each of the walks decides on `p.gap - p.reach - … - p.rounding` (or the margin moved toward zero by `p.rounding`, as `walk_kept` does), and a row on a far conic (far 1e5 and 1e6, both holdings, ε 1e-12) shows a reading that went wrong before the charge and does not after it. Each of the three point readings charges its points' `eval_rounding` into its margin. A site that shows no reachable wrong answer is still charged, since its margin is a distance it cannot resolve.
