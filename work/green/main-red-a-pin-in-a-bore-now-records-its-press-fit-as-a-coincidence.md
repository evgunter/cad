---
id: main-red-a-pin-in-a-bore-now-records-its-press-fit-as-a-coincidence
kind: issue
title: main red: a pin in a bore now records its press fit as a coincidence, where its row pins none
status: closed
opened: 2026-12-26
closed: 2026-12-27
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


## Closed (2026-12-27): re-blessed to main, two SCALAR merges

Red on main `dc7e37f3b0d` at every ε (GREEN, lane A, round 11, locally),
alike in both scenes (`pin_in_bore`, `pin_in_bore_two_variables`). It
passed on the 12-25 nightly `977a256b551`. Two moves, each bisected on
main's first parents:

1. **SCALAR's PR 11106** (`d137d907ba7`, "a rest whose area does not read is
   recorded by a point inside both faces, or is a finding"): the tally's
   `CensusUndecidable` went from 11 to 9 (green at `c6b614d83a8`, #11195).
   Its body: arm 1 of the backstop no longer calls a seat undecided once the
   face-pair arm has decided it.
2. **SCALAR's PR 11219** (`1659bda4d4d`, "a corner on record clears its
   touch, and not the wall that leaves it"): the press fit's bore and shank
   walls are recorded, `SameOpposite` at `CensusAtRest`, unproven,
   `Numeric`; `product.coincidences` is 1; the tally falls to 4 and 3 (no
   row at `6f56cef9e00`, #11289, the merge before). Its body: a round seat
   needs its pair of faces alone, and its corners are no longer asked for.

Both are what their PRs set out to do, and the row's doc foresaw this ("red
once the census decides a curved contact, then the press fit's walls are a
row to pin here"). GREEN's round 11 PR re-blesses the row: the one door line,
one at-rest row, the press fit still named undecidable, the clearance fit
not, and the tally 4 and 3. Main at `1659bda4d4d` reads exactly that. Not
from nearpoint: nearpoint's PR 11180 lies in the bisected range, and the row
was not there at the merge after it (`9f493d04389`).
