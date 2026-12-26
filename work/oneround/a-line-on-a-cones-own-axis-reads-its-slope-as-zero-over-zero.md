---
id: a-line-on-a-cones-own-axis-reads-its-slope-as-zero-over-zero
kind: issue
title: A line on a cone's own axis takes 0/0 for its distance's slope, and its run refuses with a NaN margin
status: open
opened: 2026-12-24
priority: P3
cost: E
---

## The finding

`curve_face::carrier_distance::ConeLine::on_side` (`crates/geom-brep/src/curve_face/carrier_distance.rs`) gives a line's distance from a cone its slope as `ρ′·cos α − climb·sin α`, with `ρ′ = (ρ·ρ′)/ρ` and `ρ` the distance from the cone's axis. On the axis itself `ρ` is zero, so `ρ′` is `0/0`. The run then refuses (`EndRunRead::Run`) and carries `MarginDiag(Invalid)`, where every point of it is within the zero.

Found by the delta review of the cone's run (`review/cone-run/delta.md` at `96c3bbb946` on `oneround/review-cone-run-39d1a5ea`, dm3): 15 of 120,000 fuzzed runs within the zero throughout at ε 1e-6, none at 1e-9 or 1e-12. The axis is within ε of the cone only on a needle, and only near its apex.

The witness: the cone of 1e-6 rad about `z` at the origin, the line from `(0, 0, 0.3029)` along `z`, the run from 3e-5 to 0, at ε 1e-6.

## What would close it

Along the axis `ρ` stays zero, so the slope is `−climb·sin α`. Where a line crosses the axis, any rate between its rates on the two sides bounds a convex distance from below. `Real::max` and `min` pass a NaN on, so holding the quotient to `±s` does not give either; the reading has to be formed without the division.
