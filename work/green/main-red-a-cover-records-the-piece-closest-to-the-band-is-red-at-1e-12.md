---
id: main-red-a-cover-records-the-piece-closest-to-the-band-is-red-at-1e-12
kind: issue
title: Main red at ε 1e-12: contact's a_cover_records_the_piece_closest_to_the_band reads the two spans' touches alike
status: closed
opened: 2026-12-24
priority: P1
cost: E
refs: [10178]
closed: 2026-12-24
---


Found by SPLICE's PR 9793 landing lane on main `e10a354bb7`, and reproduced by SPLICE's torus-P0 unit on main `0e1abbc94e` (local debug build).

## What

`geom-brep`'s `contact::tests::a_cover_records_the_piece_closest_to_the_band` (`crates/geom-brep/src/contact.rs`) is red at `CAD_TOLERANCE_EPS=1e-12` and green at the default ε and at 1e-6:

    thread 'contact::tests::a_cover_records_the_piece_closest_to_the_band' panicked at crates/geom-brep/src/contact.rs:4325:17:
    Touch: the two spans read apart

The `Touch` arm leans the second strip by `0.1 * band().zero()`, so at ε 1e-12 the lean is 1e-13 m, and the recorded `ContactRead::Touch` values do not span two readings (`least < most` fails: they are equal, or none is recorded; which was not read). The `Crossing` arm, leaned by 1, passes.

Reproduce: `CAD_TOLERANCE_EPS=1e-12 cargo test -p geom-brep --lib -- --exact contact::tests::a_cover_records_the_piece_closest_to_the_band`.

## Whose

The row came in with PR 10178 (`embedsmooth/contact-asks-the-tier-once`, merged as `cd1e5e3ca7`; the file at its first parent has no such test), so EMBEDSMOOTH is its likely owner.

**What done is.** The row green at every ε row: a lean that the two spans' readings tell apart at the least ε, or the fold's check read where the two touches differ.

## Closed (2026-12-24)

This duplicates EMBEDSMOOTH's
`main-red-a-cover-records-the-piece-closest-to-the-band-at-1e-12`. GREEN's
lane B closed both in PR 10421. The two spans shared their middle control
point, and so the greatest lean a touch reads: at 1e-12 all four readings
were exactly `1e-13`. With the leans `[l, l/2, l/2]` and `[l/2, l/2, l]`,
each span reads its own value at every ε (`crates/geom-brep/src/contact.rs:4308`).
