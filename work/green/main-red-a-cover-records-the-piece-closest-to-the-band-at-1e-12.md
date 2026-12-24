---
id: main-red-a-cover-records-the-piece-closest-to-the-band-at-1e-12
kind: issue
title: main red: contact's a_cover_records_the_piece_closest_to_the_band fails at 1e-12
status: open
opened: 2026-12-24
priority: P1
cost: C
---

`contact::tests::a_cover_records_the_piece_closest_to_the_band`
(`crates/geom-brep/src/contact.rs:3981`) fails on main `68dcf723d7` at
`CAD_TOLERANCE_EPS=1e-12` with "Touch: the two spans read apart", and
passes at the default ε and at 1e-6.

    CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p geom-brep --lib \
      -E 'test(a_cover_records_the_piece_closest_to_the_band)'

The touch leg leans its walls by a tenth of the band's zero, 1e-13 at
this ε. The assertion wants two different recorded values, one for each
span, and finds one or none. Whether rounding swallows the difference of
two leans that small, or the reading is at fault, was not looked at.
