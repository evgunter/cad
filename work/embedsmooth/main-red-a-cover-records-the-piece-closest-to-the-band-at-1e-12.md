---
id: main-red-a-cover-records-the-piece-closest-to-the-band-at-1e-12
kind: issue
title: Main red at 1e-12: contact::tests::a_cover_records_the_piece_closest_to_the_band reads its two spans as one value
status: open
opened: 2026-12-23
---


Found by CIW's PR 10379, whose `test (kernel)` failed it at `1e-12` alone; that PR does not touch `contact.rs`. The test landed with PR 10178, whose CI jobs were cancelled when it merged.

Confirmed on plain main at `0fb0428f65` by `probe.yml` run 51515413714 (`geom-brep`, `1e-12`): `crates/geom-brep/src/contact.rs:4008`, "Touch: the two spans read apart". The default tolerance and `1e-6` pass.

**What fails.** The touch case leans one span by `0.1 * band().zero()` and the other by half that, and asserts that the least and the greatest value recorded under `ContactRead::Touch` differ. At `1e-12` they do not. The cause was not looked for. One reading to check: the leans are then `1e-13` and `5e-14`, close to the rounding of the unit-size rows they are added to.

**What done is.** The case reads two different values at every tolerance the gate runs, or says why `1e-12` cannot tell them apart.
