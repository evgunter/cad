---
id: union-of-two-half-turns-of-a-spindle-wall-panics-in-the-rim-wedge
kind: issue
title: Joining two half turns of a part with a spindle wall panics: a rim piece's midpoint reads off its face's carrier
status: open
opened: 2026-12-24
---


A part turned in two halves and joined panics where its wall is a spindle
torus. The profile, as `(radius, height)` turned about the axis:
`(0, −0.2)`, `(1, −0.2)`, an arc turning through 40° to `(0.9, 1)`,
`(0, 1)`. One half is a revolution through π, the other through −π, and
`topo::union` joins them at ε `1e-9`, `f64`. With the arc at 40° and 60°
the panic reads:

> a point held on its face's carrier (read in band) reads Ok(Positive) against it

At 90° and 120° it reads `Ok(Negative)`. All four walls are
`SurfaceKind::Spindle`. At 150° the wall is a ring torus and the join
builds.

The message is `crates/topo/src/held.rs:222`, a `debug_assert!`, reached
from `rim_wedge::contains` (`crates/topo/src/rim_wedge.rs:983`), which
holds a rim piece's midpoint in band because the locus was decided one
with the face's boundary carrier. Here the midpoint reads definitely off
the carrier, so either the locus or the offset's reading is wrong for a
spindle face. What a release build answers is not measured, and neither
is which of the two is at fault.

Found on `canal/coaxial-arms` with main merged, while looking for shared
faces that a blend of two rims gets wrong. No blend is involved, and that
branch does not touch `crates/topo`.
