---
id: main-red-a-contacts-cover-row-reads-its-spans-apart-at-1e-12
kind: issue
title: Main red at ε 1e-12: contact's a_cover_records_the_piece_closest_to_the_band reads its two spans apart
status: closed
opened: 2026-12-24
priority: P0
cost: E
closed: 2026-12-25
---


Found by CANAL's `canal/fitted-volume` lane, running geom-brep's 1e-12
row on its diff, which does not touch `contact.rs`.

## Measured

`CAD_TOLERANCE_EPS=1e-12 cargo test -p geom-brep --lib a_cover_records_the_piece`
on main `dd6da6a20d3` (the test landed with PR 10178): FAIL, `contact.rs`'s
`contact::tests::a_cover_records_the_piece_closest_to_the_band` panics
with "Touch: the two spans read apart". It passes at the default ε and at
1e-6. The nightly's 1e-12 row runs it, and the gate runs it for a diff
that touches geom-brep.

## Owed

Whether the test's fixture stands inside the band at 1e-12, so that the
row wants a fixture stated in ε, or the reader is wrong there.

## Closed (2026-12-25)

This duplicates EMBEDSMOOTH's
`main-red-a-cover-records-the-piece-closest-to-the-band-at-1e-12`, which
GREEN's lane B closed in PR 10421 (merged 2026-12-24 06:48Z). The test's two
spans shared their middle control point, and so the greatest lean a touch
reads. With the leans `[l, l/2, l/2]` and `[l/2, l/2, l]`, each span reads
its own value at every ε.
