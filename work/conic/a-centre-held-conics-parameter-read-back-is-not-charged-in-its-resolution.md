---
id: a-centre-held-conics-parameter-read-back-is-not-charged-in-its-resolution
kind: issue
title: A centre-held conic's resolution does not charge a point's coordinates read back to its parameter, which its aspect amplifies
status: open
opened: 2026-12-13
priority: P3
cost: M
---


Filed by `conic/anchor` (PR 9159).

A point a rounding off a conic, read back to a parameter through the
conic's unit coordinates (`Conic::azimuth`), is placed along the arc by up
to `speed_hi / speed_lo` times that rounding. For a near-axial cylinder
section `3e4` long, a vertex `3e-16` off reads a parameter `3e-16` off,
whose point stands `3.4e-12` along the arc.

`carrier_resolution::resolution` charges this for an ellipse held on its
arc, as `8·u·|P|·speed_hi/speed_lo` (`Conic::readback_length`,
`READBACK_ROUNDINGS`). For a centre-held conic, `readback_length` is zero:
its semi-axes' term, `64·u·speed_hi`, holds the amplification only where
the point lies within `64·speed_lo` of the origin. A thin centre-held
conic far from the origin (`|P| > 64·b`) is charged less than its read
back can miss, and an end pin there can read the kernel's rounding as the
input's. Charging it moves centre-held verdicts, each to be judged
against an oracle (PR 7523, decision 3).

## The re-posing the arc-held form took

PR 9159's fix pass dropped the arc-held read-back charge
(`READBACK_ROUNDINGS`, `Conic::readback_length`) for a re-posing: an
ellipse held on its arc reads a point back at the foot of its
perpendicular to second order (`Ellipse::param_in`: the radial read
moved by `−(F/2)·(a² − b²)·sin φ·cos φ / |P′(φ)|²`, `F` the level read
about the anchor), so a point's distance across the arc is not carried
along it. The same step about a centre would close this row, with `F`
read about the centre (whose own rounding is `u·a`, inside the
semi-axes' term already charged). It moves centre-held bits and
verdicts, so it is left to this row.

Banded 2026-12-24 (tracker clean-up): P3, latent unsoundness: a thin conic far from the origin is charged less than its reading back can move, and no wrong answer is shown.
