---
id: a-spline-cells-curvature-is-read-by-the-interval-jet-and-splits
kind: issue
title: On a spline chart the contact's curvature over a cell is read by Surface::jet at intervals, which can enclose the whole line, so the cell splits where a one-sign curvature would part it
status: open
opened: 2026-12-14
priority: P3
cost: M
---


Found in contact-depth's fix pass (PR 8634, lane `embed/contact-depth`).

## Finding

`contact_depth` reads the relative curvature over a cell from
`Presented::along_twice_on` (`crates/topo/src/injective.rs:3445-3465`),
which takes the second derivative from `Surface::jet` at the cell's
interval parameters. On a NURBS surface that interval jet is read from
the derivative evaluation over the box, and on the first review's twist
sheet `(u, v) ↦ (u, v, (u − ½)·v²)` it encloses the whole line over the
one-sign stretch `u ∈ [0, 0.4]`. So the curvature's sign is never
decided there, `curves_off` reads no sign, and the cell splits to the
floor, though its curvature is one sign and its point reads within ε.

Pinned at `injective::contact_depth_rows::a_curvature_changing_sign_along_the_contact_is_never_within`:
its one-sign control asserts only that the control does not refuse at
its point, because its cells split.

The point reads are right since the fix pass: `jet_on` encloses the
point or piece on a spline chart (`hair`), so nothing here certifies or
refuses wrongly. It narrows: a valid spline-presented contact can walk
to the depth floor and refuse there as unresolved.

## Open

A certified second-derivative enclosure of a NURBS surface over a box
(a subdivided or Bernstein-hull reading of the second-derivative
surface), read the way `rect_jet` reads the first derivatives. When
it exists, the control row asserts `Within`.
