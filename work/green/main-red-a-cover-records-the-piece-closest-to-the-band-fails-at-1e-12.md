---
id: main-red-a-cover-records-the-piece-closest-to-the-band-fails-at-1e-12
kind: issue
title: Main red at ε 1e-12: contact::tests::a_cover_records_the_piece_closest_to_the_band reads its two spans apart
status: open
opened: 2026-12-24
priority: P2
cost: E
---


geom-brep's `contact::tests::a_cover_records_the_piece_closest_to_the_band`
fails on every run at ε 1e-12, "Touch: the two spans read apart"
(`crates/geom-brep/src/contact.rs:4008`), on main at 616e9c61d4. It came
with PR 10178 (EMBEDSMOOTH), and fails the same way at 25624e3317 on that
PR's own branch, where it passes at 1e-6 and 1e-9.

The test leans its two walls by 0.1 ε and 0.05 ε, so by 1e-13 and 5e-14
at 1e-12, and asserts that both spans recorded one value. Rounding in the
reading is the likely cause, not traced.

Found by 10021's lane, running geom-brep's lib on merged main: the other
2,843 rows pass at 1e-12.
