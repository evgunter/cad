---
id: the-census-gives-up-on-a-window-that-ends-a-nanometre-from-a-twisted-bars-corner
kind: issue
title: The census gives up on a cut that ends about a nanometre from the corner edge of a twisted bar
status: open
opened: 2027-01-02
priority: P3
cost: M
---

Found by the review of PR 12511, and seen again on its branch.

A twisted bar 4.2 mm by 3.5 mm with a climb of 10 mm, less a round bar that
begins and ends inside it and whose radius stops a gap short of the bar's
corner, so that each window ends that gap from the corner's edge, along the
side. The body has its right volume and passes `validate_geometric` and the
mesh. `validate_pseudomanifold`:

| ε | gap | census |
|---|---|---|
| 1.37e-12 | 30 ε, 0.04 nm | `CensusUnsupported { subject: CellOfPair { .. } }` |
| 1.37e-12 | 1000 ε, 1.4 nm | the same |
| 1.37e-12 | 10 000 ε, 14 nm | passes |
| 1e-9 | 30 ε, 30 nm | passes |

At 10 ε and nearer the cut is refused or undecided, as a corner of the section
on the cylinder should be. So what the census cannot read looks to be a length
of some nanometres, whatever ε is, and not so many ε: at 1e-9 no gap as small is
cut at all. Which reading gives up was not traced; the cell named is an edge.

The scenes are `near a strut by .. eps` of
`crates/sweep/examples/screw_window_probe.rs` on the branch
`finethread/review-window-probes` (dbffa5397).

## Done when

The census passes the body at a gap of 30 ε at the least ε.
