---
id: a-thorn-inside-a-voids-gap-is-called-a-crossing
kind: issue
title: A thorn of material that fits inside a void lune's gap reads as a crossing
status: open
opened: 2026-12-24
priority: P2
cost: H
---

Found by EMBEDGATE's steep-foot lane, while pinning the direction of a
pair's wedge. Priority P2: a wrong verdict, but on links built by hand. No
body that reaches it is known, and nothing bad passes: a good touch is
called a crossing.

## What

`rest::lensed` (`crates/topo/src/link.rs:5976`) reads the remainder first
and returns its verdict where that is not a rest. The remainder leaves out
the lens and keeps the horns. So where a void lies in material, a thorn
inside the void's gap reads as inside the remainder's material, and
`second_order::thorns` reports the overlap: `TouchVerdict::Crossing`. The
reading that would refuse the thorn, a horn's ray on the closed wedge
(`reaches`, `crates/topo/src/link.rs:6012`), comes after and is never
asked.

`crates/topo/src/link/README.md`, "In the link", says no horn's ray may lie
on `W`. A crossing is only proven where the thorn meets a sheet, and
nothing reads that.

## Measured

In `link/lens_rows.rs`, a void lune in a plane's material (`lune_at` with
radii 1 and 2, turned 10°, the plane's normal `−z`) rests. With a thorn
along 55° whose three edges bend by −0.375 ± 0.02 along `x`, between the
sheets' −0.5 and −0.25 there, it is a `Crossing`. The solids share no point
but the apex. The same thorn poking through a sheet (−0.25) is also a
`Crossing`, and that one is right. In a sliver both refuse `InBand`.

The same holds of a void with a mouth on each sheet (`two_corners`).

## The fix

Ask `reaches` before the remainder is read, and refuse `InBand` where a
horn's ray lies on a pair's closed wedge. That changes what a crossing
rests on: the true crossings among these are then refused too, unless the
thorn is read against the two sheets one order down.
