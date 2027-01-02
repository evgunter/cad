---
id: main-red-a-corner-of-three-planes-keeps-a-support-it-reads-as-replaced-at-one-seed
kind: issue
title: Main red (slow set): a fillet at a corner of three planes reads 3 points of a support as replaced that are there still, at one seed
status: open
opened: 2027-01-02
priority: P2
---

`a_corner_of_three_planes`
(`crates/sweep/tests/a_reach_holds_every_point_its_blend_changes.rs`) is red at
ε 1e-9 with `CAD_FUZZ_SEED=0x4eb6283bdaf1fd2c CAD_FUZZ_EFFORT=1`, on main at
`7be8f2974de` and, with the same words, on PR 11880's head:

> 3 edges along [(0.9290306026148244, 0.0897278301139354, 0.35895829271404384),
> (0.5088344933373956, 0.8445279049149932, 0.1669133793617758),
> (-0.6473219104494911, -0.7230037351889038, 0.2413295322891804)], Fillet
> 0.11131346708443508: 3 read as replaced, there still, by -3.261e-2 at
> (0.09077048100775978, -0.1047794595046841, 0.119557376459962)

So a support's region of the reach claims points that the blend left on the
support, 0.03 m deep at a fillet of 0.11 m. The nightly of 2027-01-01 passed the
row at its own seed. Not traced. The corner has one edge of the three that opens
the other way (its third direction points back), which is a place to look first.

**Done when** the seed is green, or the region's claim is narrowed and the row
says by what.
