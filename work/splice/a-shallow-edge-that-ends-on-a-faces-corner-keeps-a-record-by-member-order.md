---
id: a-shallow-edge-that-ends-on-a-faces-corner-keeps-a-record-by-member-order
kind: issue
title: A shallow edge that only ends on a face's corner is recorded as lying in the face, in some member orders
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P0
cost: M
branch: splice/a-carried-record-reads-again
pr: 11174
---


`census.rs`'s `on_plane` holds a record of a line edge in a planar face
where the edge is within the zero band of the plane for longer than the
band's escalation (10ε). An edge that leaves the plane at a sine under
about 0.1 is within it for that long at its foot alone, so an edge that
only *ends* on the face, on a corner that the two share, is held as lying
in it. The carry (`records::landings`) then lands a record on it.

**Seen** by the review of PR 11174 (branch
`splice/review2-11174-carry-rows`): a block, two adjoining 5 degree
ramps, and a prism that touches one. In 8 of the 24 orders the result
holds one record more than in the others: the prism's edge from
(1.35, −6.2865, 0.45) to (1.35, −5.715, 0.5) in the bottom face at
z = 0.5, whose corner it ends on (11.5ε in band at a sine of 0.087). The
volume is right, and the whole census finds nothing. What a result
records should not depend on the order of its members.

**A way in**: an edge that ends on the face's own vertex is structure,
and can be asked before any length is.

**It does harm**: the next operation with a plain block on such a result
is refused (`CarryRefused`, `Stale` or `Unread`), 48 of 224 that main
built before PR 10816. So it is mended in PR 11174.

## Closed by PR 11174 (2026-12-26)

An edge rests in a planar face only from cut to cut (the face's boundary, or the
edge's end), on the plane at both. One that only ends on the face is on the plane
at one cut, so its record is stale in every order of the members. The rows are
`an_edge_that_ends_on_a_faces_corner_leaves_no_record_that_it_lies_there` and,
in the slow set, `an_edge_that_ends_on_a_ramps_corner_leaves_the_next_operation_whole`.
