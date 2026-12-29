---
id: a-spline-wall-that-folds-back-over-itself-inside-one-face-finishes
kind: issue
title: A spline wall that folds back over itself inside one face passes tier 3 and finishes
status: open
opened: 2026-12-29
priority: P1
---

Found while reading what tier 3 says of the rows of PR 11649.

The wall is `drawn(&[(3, 15.0)], 3..=6)` of
`crates/topo/src/boolean/one_record_seam_rows.rs`: a straight closed spline wall
with one column of control moved, over the middle rows, back along the line through
the next two. Near `u = 0.25`, for `v` about 0.56, the wall runs along a straight line, stops
where `S_u` is zero, and comes back along the same line, so two sheets of one face lie
on one another. `drawn(&[(6, -14.0)], 3..=6)` does the same on the other side.

Measured (2026-12-29, ε 1e-9, `f64`), on the solid that
`test_support::barrel_solid(&wall, (0.25, 0.7), tol)` makes of each through the raw
Euler doors: `validate_geometric` answers `Ok(())` and the body finishes. No edge is
at fault: the edge at `u = 0.25` is smooth all along, and the fold is a sixteenth of a
knot cell away from it, inside the face.

Not known: whether an import or an op can make such a wall. A STEP file's net is
taken as written, so the likely way in is an import.

## Beside it

Two walls of the same file turn a corner along part of the edge between their two
faces, between two of the stations at which the edge is read
(`closing_at_a_corner(3..=6, 0.15)` and `drawn(&[(4, 0.5), (5, 0.5)], 3..=6)`). Their
bodies pass tier 3 and finish as well. That is the edge that no means reads, left
unmarked: `work/embedsmooth/an-unread-edge-is-left-unmarked-not-refused-at-rest.md`.

## Done when

Each of the two folded walls is refused at rest, with a row, and a wall that is
smooth there is not.
