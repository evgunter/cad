---
id: the-torus-jets-centre-held-bound-carries-the-heights-flat-charge
kind: issue
title: A centre-held conic's torus jet carries Position::height's flat charge on its pair, and the circle x torus door loses 24 answers at the band's edge to it
status: open
opened: 2026-12-13
priority: P2
cost: M
---


Found by `conic/poly-torus` (PR 9167); raised to P2 in its fix pass, because answers are lost.

`implicit::conic_torus_jet` composes `F`'s jet from first degrees along the conic: the three world coordinates of `q` and its height along the torus axis, each `geom::Position::height(c, e)` read by `ConicPoly::jet_at`. Each first degree's coefficients are set by `ConicPoly::set`, which charges a flat `rounding_charge` of its magnitude: 16u (`SHORT_CHAIN_ULPS`, `crates/geom-core/src/running.rs:51`). On a conic held at its centre that magnitude is the conic's size. The constant is `(S − c)·e`, and since `conic/polynomial` 6f446346 it is charged at its products `Σ|dᵢ·eᵢ|`, which on a centre-held conic is still `~|S − c|`. The pair is `a·(û·e)` and `b·(v̂·e)`, still charged 16u·a and 16u·b. The operations' own rounding is about `u·|S − c|` (`geom::plane_offset_rounded` reads 4e-16 m there) and a few `u·a`.

**Measured by the review of PR 9167** (`conic/review-9167`, `crates/geom-brep/src/review_probe.rs`): the flat coefficient charge is 85–95% of the jet's bound, and a running point's bound is 7–28× tighter. At `a = 1e6`, `F`'s jet bound is 2.1e-6 m of residual against the old running jet's 8.3e-8. Held on its arc the stored point is beside the arc, the coefficients are of the arc's size, and there is no gap (~3e-15 m per coordinate).

**What it moves.** The ellipse × torus door, centre-held, at default ε: no verdict moved in the lane's measurement (`a` up to 1.7e6; refused before and after). The circle × torus door at the band's edge (the review's `review_9167_circle_torus_band_edge`, 1512 readings, re-run after `conic/polynomial` 6f446346 merged): **24 of base's `Miss` answers become refusals, none gained, none wrong**, all at `f64`:

- ρ 1e2 at 15ε clear, ε 1e-12 (3 poses), pinned red by `curve_face::circle_torus::in_band_sweep::a_hundred_metre_circle_fifteen_bands_clear_of_a_torus_is_a_miss`;
- ρ 1e3 at 30ε, ε 1e-12; ρ 1e4 at 100ε, ε 1e-12; ρ 1e5 at 1000ε, ε 1e-12; ρ 1e7 at 1e5ε, ε 1e-12 (`Exhausted`);
- ρ 1e5 at 15ε, ε 1e-9; ρ 1e6 at 30ε, ε 1e-9; ρ 1e7 at 100ε, ε 1e-9.

Each now refuses `Unsettled::Tangency`, except the last at ε 1e-12, which is `Exhausted`. The review traced them to the jets' bounds: scaling the bounds by 0.15 brings back 21 of the 24.

**After merging `conic/polynomial` c49c08cc** (its `split_second` and `extent_rounded` passes) into `conic/poly-torus` 0a62dccf, the same probe at the same seed against that base: **12 of the 24 come back; 12 stay lost**, none gained, none wrong. The committed ρ 1e2 row is green again. The 12 still lost are all at `f64`:
- ρ 1e4 at 100ε, ε 1e-12 (3 poses);
- ρ 1e5 at 15ε, ε 1e-9 (1);
- ρ 1e5 at 1000ε, ε 1e-12 (2);
- ρ 1e7 at 100ε, ε 1e-9 (3);
- ρ 1e7 at 1e5ε, ε 1e-12 (3, `Exhausted`).

The rest refuse `Unsettled::Tangency`.

**The carrier net reads it too.** `carrier_net`'s `Harmonic::over` expands a conic about each span's node from `Position::height`'s jets, and widens each jet by its bound: at `Interval` a jet's value alone does not enclose the stored numbers' curve, because the height's pair is the squared frame's and its skew from the stated frame is carried only in the bound (`carrier_net::stored_curve_rows` missed by ~4.5e-12 m on a centre-held ellipse of `a = 1e6` without it). So the flat charge widens every conic's net. `within_band::rows::the_closed_forms_answer_where_the_enclosure_alone_refuses` measures it (`crates/geom-brep/src/within_band/rows.rs`):
- the enclosure alone refuses more circles at most placements, and the closed forms keep them;
- **one answer is lost**: the 1000 m ring's meridian five kilometres out, read by neither stage at `f64` or `Interval`, which the enclosure read alone on its own when the net was read about the circle's centre.

Tightening the height's charge is expected to give these back; the row's pins then move.

**The fix**: form `Position::height`'s pair (and its constant's dot) in running arithmetic, as `conic/polynomial` did for `Position::squared_distance`. Only bounds move, never a value's bits. Every first-degree reader gains; the torus jet's bound then falls to the operations' own rounding.
