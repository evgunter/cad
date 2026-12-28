---
id: main-red-a-contact-covers-touch-reads-apart-at-1e-12
kind: issue
title: "Main red: a contact cover's touch reads apart at eps 1e-12"
status: closed
opened: 2026-12-24
priority: P1
cost: E
closed: 2026-12-25
---

`contact::tests::a_cover_records_the_piece_closest_to_the_band` (geom-brep,
`crates/geom-brep/src/contact.rs`) is red on main `0e1abbc94` at ε 1e-12,
run alone in a clean checkout:

    CAD_TOLERANCE_EPS=1e-12 cargo test -p geom-brep --lib a_cover_records

    Touch: the two spans read apart

It passes at 1e-9 and 1e-6 on PR 10186's merge with main `d5dadc670`, whose
diff does not touch `contact.rs`. The row, or what it reads, came to main
with PR 10178 (`cd1e5e3ca`). Not traced further.

## Done when

The row passes at the three ε, or says at which ε it holds and why.

## Closed (2026-12-25)

This duplicates EMBEDSMOOTH's
`main-red-a-cover-records-the-piece-closest-to-the-band-at-1e-12`, which
GREEN's lane B closed in PR 10421 (merged 2026-12-24 06:48Z). The test's two
spans shared their middle control point, and so the greatest lean a touch
reads. With the leans `[l, l/2, l/2]` and `[l/2, l/2, l]`, each span reads
its own value at every ε.
