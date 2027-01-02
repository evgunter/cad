---
id: a-far-bricks-cover-rounding-witness-stands-past-the-session-box
kind: issue
title: The far-brick cover-hold row's rounding witness (offsets 1e3 to 1e8) stands past the session box and can no longer be built
status: closed
opened: 2026-12-05
closed: 2027-01-02
priority: P4
cost: E
---


Filed by `oneround/box-certify-ask` (PR 7272), which makes certification ask the session box of each edge before any check.

## What

`wedge_reach::wedge_reach_rows::a_far_bricks_plane_covers_hold_their_vertices` (`crates/topo/src/wedge_reach.rs`, main's row from `oneround/turn-lever`, PR 7440's lane) built a brick 0.3 × 0.7 × 1.1 at offsets `10^exp · (1.234567, 0.9876543, 1.1111111)` for `exp` in 0..=8 and read that each plane cover holds its vertices with the nearest distance charged its rounding (`crate::cover::holds_points`, `running::distance_toward_zero`). Its doc names the case that made the charge necessary: uncharged, at offset 1e6 and ε 1e-12, the plane's cover read as missing a vertex by rounding and the reader panicked.

Once each edge's certification asks the session box (1 km per coordinate), every offset from 1e3 up stands past the box: the brick's first edge is refused at certification (`OutsideSessionBox`, 234.9 m past at 1e3, hosted run 47467048799 on PR 7272's head `c61c7272`), so the brick is never built and the row panicked in its fixture. PR 7272 keeps the in-box offsets (1, 10, 100) and adds 800, the nearest the box allows; the 1e3 to 1e8 offsets, the 1e6 witness included, are gone.

## Owed

Whether the rounding charge still has a row that would red without it inside the box: at 800 m the nearest distance's rounding is about a thousandth of what it was at 1e6, so the uncharged read may no longer miss a vertex at any ε. A row that places the brick where the charge decides (near 1 km at ε 1e-12, or a cover read in a frame whose coordinates are large though the body is in the box), or a measurement that the 800 m row reds with the charge removed, closes this. Nothing in PR 7272 depends on it.

**2026-12-24, tracker clean-up:** banded P4, E: a test witness, with no defect behind it.

**2027-01-02, closed:** the charge is gone, so there is no row to owe it. The
nearest distance is decided as read, and
`crates/topo/src/cover/held_point_rows.rs` holds its rounding to the admission
floor on each kind of cover, to the session box's corner.
