---
id: main-red-the-grazing-cut-end-poses-read-otherwise-at-1e-6
kind: issue
title: Main red at 1e-6, the grazing cut-end row's poses read otherwise than pinned, ten of them carried or an open end in band where the pin says read in band
status: open
opened: 2026-12-29
priority: P3
cost: E
---

`geom-brep::all cone_pair_section::a_cut_end_by_a_grazing_crossing_is_read_on_its_own_arc`
(`crates/geom-brep/tests/cone_pair_section.rs`, slow set) is red on main
`526973b5ecf` at `CAD_TOLERANCE_EPS=1e-6`, in hosted probe 52480563466
(`--ignore-default-filter`). SECTCONE's `sectcone/cone-pairs-own-region`
met it in its own 1e-6 probe (52460314149, head `22eccb213ab`) with the
same outcomes, character for character, so that lane does not move it.
No open item names the row; the item that added it,
`work/sectcone/a-cut-end-near-a-grazing-crossing-lies-on-two-branches-within-their-pads.md`,
is closed.

## Measured

The row pins each pose's outcome per ε and compares the list whole
(`pin_moved`). At 1e-6, ten of its 34 outcomes read otherwise:

- the bite over the ball of radius `0.86` about `(0, 1.3, 1)`, both
  orders: **carried**, where the pin says read in band;
- the bite over the ball of radius `0.88279` about `(0, 1.3, 1)`, both
  orders, and the same ball under motions 0 and 1, both orders: **open end
  in band**, where the pin says read in band;
- an oblique rod, both orders: **open end in band**, where the pin says
  read in band.

Every other pose reads as pinned. A carry and an open end in band are
each at least as far along as a read in band, so what is to be read
again is likely the pin. Not traced: which merge moved them.

## Done when

The row states its answer at 1e-6 and is green there, at the default ε
and at the least ε as well.
