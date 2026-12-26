---
id: a-stretched-image-keeps-a-moving-coefficient-unstretched
kind: issue
title: A chart image stretched to a longer parameter drops how a zero coefficient or a unit stretch moves, so its derivative is wrong at a dual
status: open
opened: 2026-12-26
priority: P1
cost: M
---

Found by the sweep of CURVE's `a-duals-plain-constant-reads-every-slot-and-its-readers-select-by-tangent`: a branch selected by value, as DL5.3 (geom-core README) asks, that does not carry the tangent.

## The sites

- **`Pcurve::stretched`** (`crates/geom-brep/src/pcurve_cache.rs`). A `Channel::Free` whose `a` and `b` are zero in value has `l` divided by `k`, and keeps `a` and `b` as they are. The stretched image must be the old one at `s/k`, whose moving part is `ȧ·cos(s/k) + ḃ·sin(s/k)`. The restated channel reads `ȧ·cos s + ḃ·sin s`.
- **`topo::transform`** (`crates/topo/src/transform.rs`, `let stretched = stretch.point_value() != Some(1.0)`). A stretch that is 1 in value and moves leaves every image and stored row as it was, while the edge's `param_start` and `param_end` are multiplied by it and do move. Read, and not run.

## Measured

`u(t) = 2 + a·cos t + t` with `a = 0` moving at rate 1, stretched by `k = 2` and read at `s = 2`, at `Dual64`: `(3.0, −0.4161)`, where the image it restates reads `(3.0, 0.5403)` at `t = 1`. So the value is right and the derivative has the wrong sign.

## What the fix has to settle

`cos(s/k)` is no term of `Channel::Free`, so the channel cannot hold the right derivative as it stands. The value is no reason to refuse (ERROR-DESIGN E9). The second site needs only that the images be stretched wherever the stretch is not a constant 1, or that they move as the stretched ones do (`SpanLocate::read_exactly`).

A dual's `plain_constant` answers for its value since CURVE's row, and that makes neither site reachable by more inputs: both read `point_value`, which never read a tangent, and no reading ahead of them in the transform asks `plain_constant`.
