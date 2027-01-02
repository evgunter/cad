---
id: main-red-a-far-long-torus-meridian-is-kept-by-a-closed-form-now
kind: issue
title: main red (slow set): the_closed_forms_answer_where_the_enclosure_alone_refuses finds a torus's meridian kept by a closed form that its pin says is read by neither
status: closed
opened: 2026-12-26
closed: 2026-12-28
pr: 11976
---


`geom-brep` `within_band::rows::the_closed_forms_answer_where_the_enclosure_alone_refuses`
(`crates/geom-brep/src/within_band/rows.rs:487`) fails on `origin/main` at
`687c592232`, at the default ε:

```
at Vec3 { x: 3000.0, y: -3000.0, z: 3000.0 }, radius 450, tube 0.3, scalar 0: kept by a closed form
  left: ["torus × outer equator", "torus × inner equator", "torus × meridian", "sphere × small circle", "sphere × tilted great circle"]
 right: ["torus × outer equator", "torus × inner equator", "sphere × small circle", "sphere × tilted great circle"]
```

The meridian of a 450 m ring three kilometres out is now read within the band
at `f64`, where the row pins it as read by neither stage. Found by PR 9980's
run of the crate's whole slow set, and it fails there with the same figures.
Not read further: which commit moved it, and whether the new answer is a
sound reading or only one that clears.

## Done when

The commit is named and its answer for the meridian is shown sound, with the
row pinned again and its comment on neither stage reading it corrected; or
the reading is put back.

## Closed 2026-12-28 (GREEN, lane C, PR 11976)

Bisected to ONEROUND PR 11570 (`6b26d0a235c`; its first parent `d209385d470`
holds the old pin), "Nine world-difference decisions lose their rounding
charge". It takes the hand rounding charge off the circle's meridian
deviation, whose worst case was 2.3 of its 32·u·D, so a pose that the charge
used to swallow is answered. The meridian three kilometres out is now kept by
the closed form at `f64` and at `Interval`, and the enclosure alone still
refuses it. Re-blessed with that reason, and the comment that said neither
stage reads it is corrected. Passes at every ε.
