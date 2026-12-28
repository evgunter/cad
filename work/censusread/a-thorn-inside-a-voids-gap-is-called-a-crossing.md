---
id: a-thorn-inside-a-voids-gap-is-called-a-crossing
kind: issue
title: A thorn of material that fits inside a void lune's gap reads as a crossing
status: closed
opened: 2026-12-24
closed: 2026-12-28
priority: P1
cost: M
---

Found by EMBEDGATE's steep-foot lane, while pinning the direction of a
pair's wedge. Priority P1: a valid body, put together by hand (two kinds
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

## A body whose gap has a mouth on each sheet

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

## A body whose gap main read already

A block cornered at a point `c`, round a cavity whose two cylinder walls
kiss along a line that ends at `c`, with a thorn of material standing in the
cavity's gap, its tip at `c`. The thorn touches the rest at `c` alone, and
without it the solid rests. With it, main at `2057ed3ffa9` reads a crossing,
and the whole census reports `BoundaryCrossesItself` at `c` and nothing else.
The self-touch reads as a crossing too where the thorn runs back to the
cavity's far wall, which makes the solid connected.

Both are put together by the test helpers of `census/self_touch_curved.rs`.
No operation tried makes one; each refuses before the self-touch is read:

- the thorn as a box less a ball tangent to its edge
  (`CurvedPierceUnsupported`);
- the thorn as the common part of two cusped slabs
  (`CrossingsAlongAContactLine`);
- the block less the cavity, which touches the block's face at `c`
  (`Escalated`, at a corner).

So a union of the spike with the hollow block was never reached. An imported
body was not tried.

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

## 2026-12-28: fixed (EMBEDGATE)

Main at `405b44efc9d` still reads the posts and the connected solid as crossings,
at ε 1e-9, 1e-6 and 1.37e-12. The loose thorn in the cavity was not run there.

`rest::lensed` leaves a ring of horns whose ray reaches a closed `W` out of
the remainder and refuses in band, unless the rest is a crossing without it.
The argument is in `crates/topo/src/link/README.md`, "A ring of horns on `W`".
A thorn that pokes through a sheet there was rightly a crossing and is
refused now too: nothing reads the two apart. The refusal is held as a note,
so a crossing found over another pair's wedge in the same link still stands.

So a valid body, the thorn in the cavity's gap, is refused as undecided. What
would read it is one order down, at the ring's ray: each of its edges' bends
against both sheets' bends there. All decidedly between the two, the ring
stands in the gap and may rest; one decidedly past a sheet, it is a crossing.
That is `a-thorn-that-fits-between-two-walls-is-refused-undecided`.

Rows:
`a_thorn_standing_in_a_cavitys_gap_is_no_crossing` and
`a_thorn_between_two_posts_is_no_crossing` (the bodies),
`a_ring_of_horns_on_a_lunes_wedge_is_no_crossing` and
`a_ring_between_a_mouth_on_each_sheet_refuses`.
