---
id: main-red-a-cover-records-the-piece-closest-to-the-band-at-eps-1e-12
kind: issue
title: "Main red: geom-brep contact::tests::a_cover_records_the_piece_closest_to_the_band at ε 1e-12, the two spans read apart"
status: open
opened: 2026-12-24
priority: P1
cost: E
---

Found by `importgate/curved-rings` (2026-12-24) in its gate's
`test (kernel)` job, and reproduced on main's own tree at `b5f71c32d3e`,
which holds PR 10178: red at `CAD_TOLERANCE_EPS=1e-12`, green at 1e-9.

`crates/geom-brep/src/contact.rs:4325` panics with "Touch: the two spans
read apart": at that ε the `Touch` readings the test records are all one
value (`least < most` fails), or there are none. Which of the two, and which
merge brought it, was not looked at.
