---
id: a-cone-partners-sine-is-a-root-of-one-less-its-squared-cosine
kind: issue
title: pair_section::cones reads a partner cone's sin α as √(1 − cos²α)
status: closed
opened: 2026-12-11
closed: 2026-12-25
priority: P3
cost: E
rides_with: the-cone-stores-its-slope
---

Found by `oneround/sine-pose`'s sweep for a sine formed as `√(1 − c²)`, which loses digits as `c` nears 1: `√(1 − (1 − η)²)` is `√(2η)` known only to about `√u` absolutely when `c` itself is rounded.

`crates/geom-brep/src/pair_section/cones.rs`, the partner-gap reading (`(None, Some(cos))` arm): `sin = √(1 − cos²)` of the partner cone's stored `cos α`, fed to `implicit::cone_offset`. For a needle cone (`α` small, `cos α` near 1) the sine is known only to about `√(2u)`, a relative error of `√u/α` on the cone's offset; the half-angle is stored, so its sine can be read directly.

## Closed

2026-12-25, PR 10890. The partner's reading holds its slope and goes
through `implicit::cone_elevation`, so no sine is formed from a cosine.
