---
id: a-thorn-inside-a-voids-gap-is-called-a-crossing
kind: issue
title: A thorn of material that fits inside a void lune's gap reads as a crossing
status: closed
opened: 2026-12-24
closed: 2026-12-25
branch: censusread/thorn-in-the-gap
priority: P1
cost: M
---

Found by EMBEDGATE's steep-foot lane, while pinning the direction of a
pair's wedge. Priority P1: a valid body, put together by hand ("A body"
below), is told that it crosses itself. Nothing bad passes.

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

## A body

Found by the review of PR 10683. Two half-disc posts
(`tier3_tests::half_disc`, radius 0.8), the upper turned by 60°, with
`thorn_and_corner`'s thorn at 30° in the gap between them, are grafted into
one solid with their tips on one point. They share no other point. The whole
census reports `BoundaryCrossesItself` there. It does so at 20° too, with
radii 0.6 and 0.9, and off the origin; with no thorn, or with the thorn
behind the posts at 200°, it reports nothing. The gap has a mouth on each
sheet, so `second_order::overlap` is what reads it: before that, the touch
was refused as undecided. No boolean tried makes the body.

## The fix

Ask `reaches` before the remainder is read, and refuse `InBand` where a
horn's ray lies on a pair's closed wedge. That changes what a crossing
rests on: the true crossings among these are then refused too, unless the
thorn is read against the two sheets one order down.

## Read 2026-12-26 (nothing run)

Still so on main: `rest::lensed` (`crates/topo/src/link.rs`) returns any
remainder verdict that is not `Rest` before the loop over the lenses that
computes `reaches`.

- `reaches` uses only the wedge, `sectors[j]` and the horns that are no caps
  of that lens, and nothing from the remainder. So it can be asked first
  without other change. `crowded`, beside it, uses none of the remainder
  either; `around` does.
- Asked first and returned as `InBand`, it would also come before
  `crosses_in_ball` of the other lenses in the same link, so a crossing found
  there would turn into a refusal too, beyond the thorn cases named above.
  Holding the note and returning it only where the remainder's verdict is
  `Crossing` would leave those alone.

## Closed

The thorn is read against the two sheets one order down, not refused
(`second_order::in_gap`; `crates/topo/src/link/README.md`, "A ring in a gap").
One that fits the gap rests, and one with a corner decidedly past a sheet
crosses. A needle in a sliver is read the same way. What stands beside a pair is
still not read: `a-ring-beside-a-pair-on-its-wedge-is-not-read`.
