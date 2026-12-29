---
id: an-azimuth-over-a-box-that-reaches-zero-length-reads-angle-zero-and-says-nothing
kind: issue
title: An azimuth read over a box that reaches zero length answers the angle 0, which no member may have, and leaves nothing undecided
status: closed
opened: 2026-12-24
priority: P1
cost: M
branch: curve/azimuth
closed: 2026-12-26
pr: 11465
---

`crates/geom/src/azimuth.rs`, `read_in_as`: a direction whose components'
enclosures both reach zero (`is_undirected`) reads the angle `0`, takes no
decision and logs none. `principal`'s doc says so on purpose, for a
direction that has no length at any member. Over a box some members do have
a length, and their angle is not `0`: the answer is a point that leaves them
out, and nothing tells the caller.

**Measured** on `die_pips`, one leaf over variable 15 at ±1e-3 (ε 1e-9, the
instrument `what_each_variable_answers`, `CORPUS_DOC=die_pips`), on the
branch of PR 10503. `ConicPoly::crest`, asked by `curve_face::pose`'s
`plane_conic` for the angle of a graze, has the direction
`y ∈ [−0.044, 1.304]`, `x = 0`. The witness decides
`geom::ConicRead::HarmonicCrest` and reads `π/2`; the leaf reads `0`. The
pose has already decided `PlaneParallel` Positive, so the conic is tilted
and its crest has a direction.

**What it does today**: the leaf is refused, `Parted` at the missing
decision (`die_pips` 15). It certifies at ±1e-4. So no wrong certificate was
seen; the record's comparison is what stops it. A reader that never compares
its record with a witness's is handed the wrong angle.

**Cure to weigh**: over an enclosure whose length may be zero and may not,
leave the reading undecided, so that the leaf is split, or read the whole
window, as `Azimuth::near` does. A direction that is zero at every member
keeps `0`.

**Not looked at**: the other callers of `principal_as` and `principal_in`.

- 2026-12-24 — **`die_tool` 18, 23, 26, 27 and 30 at ±1e-3 part at the same
  reading** (ATTEMPTS): after `BellyGraze` Zero and `PlaneParallel` Positive the
  witness decides `HarmonicCrest` and the leaf does not. The other 28 of its
  variables certify (5) or stop undecided (23).

## Closed

By PR 11465 (2026-12-26). An enclosure that reaches zero length reads a whole
turn, and states its cut side as every finite direction read by `principal`
and its kin does. Undecided, that is the window, and the leaf is split. Wholly
in band the side is zero, and the read is the turned formula's own range,
`[0, τ]`, so it holds each member's own read. A direction of no length still
reads `0`, and states zero.

**On the instrument** (±1e-3, one leaf, ε 1e-9): `die_pips` 15 and `die_tool`
18, 23, 26, 27 and 30 no longer part; each stops undecided. How far a split leaf
then certifies is a line in
`the-dies-pip-refuses-past-ten-micrometres-on-second-order-readings`.

**The other callers** are the table in the PR's body. Filed from it:
`an-angle-read-over-a-box-that-reaches-zero-length-has-a-tangent-of-zero`,
`a-witness-exactly-on-an-axis-leaves-a-box-with-rounding-dust-undecided-at-every-width`,
`a-sheet-windows-read-over-a-box-astride-its-renames-mark-takes-one-copy-silently`
and BOXFINISH's
`a-turned-tie-break-at-the-boxs-edge-counts-as-a-wall-of-the-witness-chamber`.
