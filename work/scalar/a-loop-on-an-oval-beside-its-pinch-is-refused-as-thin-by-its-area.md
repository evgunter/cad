---
id: a-loop-on-an-oval-beside-its-pinch-is-refused-as-thin-by-its-area
kind: issue
title: A wide loop on a torus's oval within 1e-11 m of its pinch is refused as thin, with an area for its distance
status: open
opened: 2026-12-24
priority: P3
cost: E
---

Found while check 6 was made to refuse a turn that it does not read.

## What

The section of a donut (ring 2 m, tube 0.5 m) by a plane parallel to its axis is one oval, metres across. Where the plane comes near the inner equator (1.5 m out), the oval pinches to two lobes. The loop on it is read down to a plane 1e-11 m short of the equator, and from 7e-12 m on both its faces refuse (`f64`, ε 1e-9):

`LoopTurnUnread { why: Thin, gap: [-1.24, 20900] }`, against the band `(2.2e-308, 4.5e-308)`.

Two things are wrong there:

- **It is not thin.** The search finds a point deep in a lobe, and that point reads the turn. Its answer is then held against the area (`Region::search`, `sum.turn_past`), whose enclosure a spiric near its pinch never narrows, at any piece count.
- **`gap` is not a distance.** The two `map_err(thin)` of `Region::search` (`crates/topo/src/loop_winding/turn.rs`) hand on the margin of an area, or of an angle, under the field that is documented as "how far from every edge the deepest point found stands". So the message prints square metres as a length, and its lever, "make the loop wider where it is thin", moves nothing.

## Who meets it

No body that a door is known to build. An operation should refuse the section first, since the plane stands within the band of touching the torus on its equator (not run). That holds at every admitted ε: the least, 1.37e-12, has its band end at 1.37e-11, where the loop still reads. A body built by raw operators does meet it. Check 6 passed such a face unread, and now refuses it.

## Shape of a fix

A reason of its own for a loop whose point reads a turn that the area neither confirms nor denies, ending as a limit of the kernel, with the distance the point stands off. Or the area at a pinch, enclosed by a form that holds there (`spiric_segment_term`).
