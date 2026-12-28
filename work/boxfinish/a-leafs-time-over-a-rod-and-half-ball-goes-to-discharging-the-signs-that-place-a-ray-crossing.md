---
id: a-leafs-time-over-a-rod-and-half-ball-goes-to-discharging-the-signs-that-place-a-ray-crossing
kind: issue
title: A leaf's time over a rod and half ball goes to discharging signs, most of them placing an edge's root in the ball's trim
status: open
priority: P2
cost: M
opened: 2026-12-25
---

**Measured** on `472a7d84634` of `boxfinish/a-half-ball-on-a-rod-certifies`, a dev
build at opt-level 1: the document of a rod of radius 1 joined with a half ball on
its cap, the rod's length 2 free within a half-width. One leaf takes about 15 s.
At 1e-3 the box certifies in 16 leaves and 463 s.

Fourteen stack samples of one leaf at a half-width of 1e-6, every sample the
drive's one working thread:

| on the stack | samples |
|---|---|
| `discharge_checked` and `discharge_in` (`crates/geom-core/src/sym.rs`) | 14 |
| `form_in`, or `poly_subst_square`, or a `gcd` straight under it | 14 |
| a polynomial `gcd` | 8 |
| `place_root`, by `between_ends` and `walk_pieces` (`crates/geom-brep/src/curve_face/carrier_distance.rs`) | 10 |
| of those, a ray's crossing asked of the ball's region (`crates/topo/src/sphere_region.rs`) | 8 |

So the time is in discharging signs symbolically, and most of it is in placing an
edge's root in a face's trim. Fourteen samples show where the time is, and not
its exact shares.

**Not known:** how many signs are discharged and how many are the same question
again; whether they need the symbolic rung at all, or a numeric reading would
decide them; what the time is in a release build.

A lane that drove the same shape without the changes above reports 97 s for a box
of half-width 1e-8 that built, and 52 s for one of 1e-3 that refused (BOXFINISH,
2026-12-25). Its build was not compared with this one.

## How to take the samples

Build a dev binary that drives the document with one leaf allowed, run it, and
every second or so read its stacks:

    gdb -p <pid> -batch -nx -ex "thread apply all bt 90"

Count each function once a sample. gdb stops the process while it reads, so the
leaf took 128 s of wall time under it.

## Attributed by asker

**Measured** on the same document and build kind, one leaf at a half-width of 1e-6. Two
askers took most of it, and neither could use what the identity test says: the scan that
picks a ray's closest crossing (PR 11079: a pick is asked for no proof) and the cull that
asks whether an edge is clear of a ray's leg (6 asks, 107 s; PR 11078 reads it as a
bound, which is asked for none).

| | one leaf |
|---|---|
| both asked with a proof | 268 s |
| the pick without | 114 s |
| the cull without as well | 11 s |

What is left is 3,584 asks of the identity test in 10.9 s, none over 0.6 s. By asker,
the seconds and asks of the five largest: `EndRunRead::At` 4.4 s in 481,
`EndRunRead::Run` 2.5 s in 252, `PeriodRow::NearMark` 1.2 s in 155,
`ChartIncidence::Sphere` 0.8 s in 35, `LinkRead::Wedge` 0.5 s in 70. The asks counted here
proved nothing.

**Not known:** how many of the 733 `EndRunRead` asks are the same question again, and
whether a reader of theirs needs to know a proven zero from an undecided margin.

**Done when** the leaf's time is attributed by count (signs discharged, by asker,
and how many repeat), and the largest part of it is either cured or shown to be
needed.
