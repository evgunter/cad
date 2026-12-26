---
id: main-red-a-pin-in-a-bore-now-records-its-press-fit-as-a-coincidence
kind: issue
title: main red: a pin in a bore now records its press fit as a coincidence, where its row pins none
status: open
opened: 2026-12-26
---

## Finding

`coincidence_door::a_pin_in_a_bore_is_a_contact_the_census_cannot_look_at`
(`crates/editor-core/tests/coincidence_door.rs:2984`, slow set) is red on
main at `76be218f75`, at the default ε (run 51920467470). It passed in the
12-25 nightly (51731502766, main at `977a256b55`), so the change is between
the two. Not bisected.

The row pins that no node decides a coincidence on `pin_in_bore`. One is
now recorded:

- between the bore's wall and the shank's wall (two `Band` faces);
- `SameOpposite`, at the site `CensusAtRest`, with margin 0, discharged
  `Numeric`.

The row's own docs foresee this: it goes red "once the census decides a
curved contact (then the press fit's walls are a row to pin here)". So the
answer may be right and the pin stale. That still has to be checked, and
whether the clearance fit beside it still records nothing.

One place to look first, by its subject alone: `3a31d5fdb44` ("the result
gate asks a curved pair what it asks a flat one").

