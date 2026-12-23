---
id: a-shared-section-edge-running-on-along-an-unshared-one-at-a-straight-angle-is-read-by-no-run-on-a-sphere
kind: issue
title: A sphere's shared section edge running on along an unshared one at a straight angle is read by no run: reading_in's one-shared arm still asks runs_through
status: open
opened: 2026-12-22
refs: [two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens]
---

## Finding

The one-shared half of `embed/section-run-through-junction`, left out of
that unit. `reading_in`'s one-shared arm (`crates/topo/src/injective.rs`)
admits a curved next edge where `runs_through(s)` or the two lean apart by
a decided amount. On a chart with a periodic axis, a shared edge whose
unshared next edge leaves at a straight angle has no reading, and the face
is `Structural` at the vertex at every depth.

**Witness**: the spline-edge union (donut ∪ moved ball) of
`germ_sphere_torus_placements`. Its section crosses the torus's own seam,
so on the sphere face `5v7` two arcs of the section meet at 9v1 and at
12v1 at a straight angle, shared with two different torus faces. The pair
`5v7`, `6v1` refuses at 12v1. With this scope lifted beside the
both-shared one in a scratch build it is `Embedded` after 200 splits (`refs`,
"Two scopes, not one").

That body has two more obstacles, each with its own row
(`a-toruss-coordinate-line-corner-beside-a-projected-section-row-is-read-by-no-corner-reading`
and
`two-faces-each-read-by-a-run-past-one-shared-edge-at-its-vertex-are-parted-by-no-separator`),
so this alone does not turn it.

The same gap on a cylinder is
`a-cylinders-shared-arc-running-on-along-an-unshared-arc-at-a-straight-angle-is-read-by-no-run`,
which had no measured body.

## What a fix needs

The region argument is `shared_run`'s: each edge under a turn in the
chart. What differs is the zero. Past the vertex it lies on the edge the
pair does not share, so it is `past`, and `past_read`'s argument for a run
on along the next edge has to be made on a periodic chart: another lift of
the shared edge must not pass through the unshared part in `R`.

**"Under a turn" by kind is still asked in three places this unit will
meet.** Two shared edges are asked their own rows' reach in the chart
(`shared_run`, `crates/topo/src/injective/one_run.rs`). Beside it
`crates/topo/src/injective.rs` still takes the same premise from the edge's
kind and its parameter span: `walls_run` (a torus's one-shared wedge),
`alone_run` (a vertex shared alone) and `conic_arc`, which `alone_run`
asks, both through `under_a_turn`. Say whether they become the one
question, asked of the reach.
