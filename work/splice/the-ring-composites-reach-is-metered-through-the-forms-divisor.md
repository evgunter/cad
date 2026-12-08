---
id: the-ring-composites-reach-is-metered-through-the-forms-divisor
kind: issue
title: The ring composite's reach is metered through the form's hull divisor, R/r too long on a thin torus
status: closed
closed: 2026-12-06
pr: 8520
opened: 2026-12-02
priority: P1
---



Found by SCALAR's crossing-parameter unit, 2026-12-02. MEASURED.

`composite::walk::reach` bounds the stretch of the carrier on which a point can read ON about a crossing: a point that reads ON has `|f| ≤ zero · divisor`, and `|f|` grows from its zero at the slope row's least coefficient or faster. `divisor` is the walk's upper bound on the form's distance divisor over the net's hull (`walk::divisor`), the same one that meters every reading of `f`. On a torus it is `(√F + r)(F + r²)` with `F = (ρ + R)² + z²`, about `8R³`, where the form's true factor at the tube is about `8R²r`: the bound is `R / r` too large, and so is the reach.

Reach of a cubic's crossing, in zero bands (`10⁻⁹` m) along the edge, against the band over the sine:

| surface | sine | reach | band over sine |
|---|---|---|---|
| plane | `10⁻³` | 1,000 | 1,000 |
| torus 10 m by 1 m | `10⁻²` | 1,100 | 100 |
| torus 100 m by 0.1 m | `10⁻²` | 100,000 | 100 |
| torus 100 m by 0.1 m | `10⁻³` | 1,230,000 | 1,000 |
| torus 100 m by 1 cm | `10⁻²` | 1,130,000 | 100 |

The plane's and the thin torus's first are pinned (`composite::crossing_parameter_rows`); the rest were read by a scratch row that is not committed.

What it costs: a crossing of a thin torus refuses (`Unsettled::Reach`) wherever an end of its edge, a crease, another crossing or the face's trim lies within about `(1 + reach / zero)` escalations of it: over a millimetre on the 100 m torus, where the band over the sine would be a micron.

What it asks: the stretch bounded by the crossing's own transversality: a lower bound on the metred residual's rate along the carrier over the part of the piece the walk has shown holds every point within the band (`walk::within_the_band`), in place of `divisor / slope`.

## Closed (SPLICE, PR 8520, 2026-12-06)

`walk::divisor` bounds the form's distance divisor over a box's own range of `ρ`, its least as well as its greatest: `max((a + r)(b² + r²), (b + r)(a² + r²))`, with `a²` and `b²` the two tube distances' greatest over the box. That is about `8R²r` on a box near the tube and `8R³` on one that reaches the axis. `walk::reach` reads it over the hull of the within-band part of the crossing's piece (`piece_divisor`). The reach is then the crossing's own transversality: the band over the sine, to under a tenth. Reach in zero bands, before → after: plane `10⁻³` unchanged; 10 m by 1 m at `10⁻²`: 1,106 → 100.5; 100 m by 0.1 m at `10⁻²`: 100,261 → 100.0; at `10⁻³`: 1,228,427 → 1,000.4; 100 m by 1 cm at `10⁻²`: 1,129,759 → 100.0. Pinned in `curve_face::composite::crossing_parameter_rows::on_a_ring_the_crossing_is_the_residuals_and_its_reach_the_band_over_the_sine`. An end cut 1e5 bands past the crossing now places it inside. An end within the reach reads ON, and the crossing is joined to it.
