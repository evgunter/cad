---
id: main-red-the-base-cuts-on-grid-interval-leg-reads-embedded-at-1e-12-against-its-departure-pin
kind: issue
title: At ε = 1e-12 a cone cut out through its base reads Embedded on the grid as built at Interval, against its pin of Departure
status: closed
opened: 2026-12-09
closed: 2026-12-24
priority: P2
cost: E
---


## Finding

Found by ATREST's curved-count unit (PR 8804) on 2026-12-09, and not
traced.

At `ε = 1e-12`, hosted `probe.yml`, slow set:
`self_intersection_proves_injectivity::a_cone_cut_out_through_its_base_holds_in_every_placement`
panics with "the base cut on the grid AsBuilt at Interval (ε = 1e-12):
refuses at Departure: Embedded". That is `THROUGH_BASE_ON_GRID` as
built. The row pins every `Interval` leg at 1e-12 except the off-grid
one as built to `Departure`. This leg now reads `Embedded`.

**It is on plain main.** It fails the same way on main (run 48275734177,
ref `atrest/cc-main-12`), on PR 8804's branch (runs 48275766798 and
48480506416), and under the census-at-split scaffold with F49 (run
48271242416). Under the scaffold without F49, the row fails earlier, on
the split's own census. The default ε and 1e-6 legs pass.

Because the row stops at the first leg that fails, the legs after it
(the other three placements) are not exercised at 1e-12. Since PR 8804,
that includes their census checks.

Owed: find the merge that moved it, and trace whether this `Embedded`
is a true certificate before the pin moves. A pinned refusal that turns
`Embedded` is not re-pinned on the move alone (the
`main-red-the-near-flat-off-grid-cone-cuts-far-interval-leg-reads-embedded-at-1e-12-against-its-departure-pin`
precedent).

## Closed (2026-12-24, tracker clean-up): fixed

The departure pin is gone. `a_cone_cut_out_through_its_base_holds_in_every_placement` now asks that the cut hold and its census settle at both scalars, on and off the grid.
