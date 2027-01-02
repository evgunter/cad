---
id: turned-lunes-of-one-spindle-sheet-are-not-counted-together
kind: issue
title: The faces of one spindle sheet or of one spline net with two poles, each turned round, are not counted together
status: open
opened: 2026-12-25
priority: P2
cost: M
---


Check 6 counts how often the faces of a seam region claim their surface, on
a sphere and on a torus (`crates/topo/src/props.rs`, `read_seam_regions`).
It counts nothing on a spindle's sheet. A lune of a sheet passes both of its
apexes, so its loop encodes no side (`crates/topo/src/validate.rs`,
`NoSide::BothPoles`), and nothing in check 6 holds its bit. Three lunes or
more, all turned, claim the sheet `n − 1` times over. On a sphere the census
refuses that as `SeamRegionOvercovered`.

## What was measured (2026-12-25, ε 1e-9)

A lemon (`R = −0.5`, `r = 1`) and an apple (`R = 0.4`), revolved whole and
split by `mef` into 2, 3, 4 and 5 lunes. The volumes are the raw door's,
`topo::test_support::measure_unvalidated`:

| body | as built | all lunes turned |
|---|---|---|
| lemon, 2 lunes | 0.7912 | −0.7912 |
| lemon, 3 lunes | 0.7912 | −1.5824 |
| apple, 3 lunes | 9.1283 | −18.2566 |

Check 6 names no lune, and the volume is negative, which check 7 refuses.
Check 7 itself was not seen to do so here: the split bodies also carry
`DescriptionNotAdjacent` and `MergeableFacesAtRest`, and check 7 runs on a
clean report alone. One lune turned among others is `LaminaWedge`.

## What is open

A turned sheet region on a body with enough other volume to stay positive.
None was built: a Boolean of a lemon or an apple with a brick or a round pin
refuses (`CurvedPairUnsupported`, ten of each tried).

A brick less an enclosed lemon or apple does build, and its volume stays
positive with the void's sheet turned. Check 10 refuses that body, at ε
1e-9, 1e-6 and 1.37e-12: `SolidOuterShells` with two outer shells
(`crates/sweep/tests/a_cap_with_poles_on_its_loop_is_held.rs`,
`a_sheet_turned_alone_is_refused_by_the_measure_or_the_shells`). So this is
no wrong answer that a door is known to give.

## The likely way

PR 11092's cover for a torus: what the members' areas leave, brought into
one turn of the surface. A sheet closes round its axis as a torus does, and
ends at its two apexes.

## A spline net with a pole at each end (2026-12-26, SPLINEWALL)

The same gap, since PR 11668 passes the bit of a net's lune unheld
(`ChartSideUnread::Unencoded` in `crates/topo/src/spline_trim.rs`). Measured by
that PR's review: the wall of a 1/8 wedge of an egg
(`topo::test_support::PoledWall`) split into two lunes, both turned and their
rows minted again, gives the volume −2.011, which check 7 refuses
(`NegativeVolume`). On a body whose other volume keeps the sum positive no
check would name the lunes. None was built.

The count that mends a sheet serves here too: a net closes round its poles and
ends at them.
