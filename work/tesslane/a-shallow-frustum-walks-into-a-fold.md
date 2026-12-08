---
id: a-shallow-frustum-walks-into-a-fold
kind: issue
title: a shallow frustum whose rims take different chord counts refuses FoldedTriangle on the walk at N = 8
status: open
opened: 2026-12-08
priority: P1
cost: M
---


Found by the pieces-a-turn traces (`how-few-pieces-a-turn-the-angular-cap-can-allow`, "Traces", trace 3). A valid body refuses at today's N = 8, so it is a defect reachable now and not a width that holds N up.

## The body

The polygon (0.5, 0), (0.95, 0), (1, 0.01), (1, 0.5), (0.5, 0.5) revolved a full turn about `y` (`split_rulings::turned`, `Revolution::Full`): a tube whose outer wall steps out through a cone face of half-angle 78.7° (`atan(0.05 / 0.01)`) from a small rim of radius 0.95 at y = 0 to a large rim of radius 1 at y = 0.01. No split, no boolean.

## What it answers

Measured on main `eaeb695ce` (N = 8, default ε, debug, a scratch test not committed), `mesh::tessellate`:

- δ 0.0728 and δ 0.075: `FoldedTriangle` on the cone face (6v1), raised by `trimmed::walk_face` at its own return (no cure; instrumented, not read off the message).
- δ 0.065, 0.07, 0.08: meshes, closed. A 40-point sweep from δ 1e-3 to 2 refused at 0.0728 alone.
- The frusta (h, r1) = (0.02, 0.9), (0.05, 0.9), (0.1, 0.8), (0.02, 0.6) mesh at all 40 δ.

At δ 0.0728 the large rim is chorded in 9 pieces of 40° and the small rim in 8 of 45°. The folded triangle has its side on the large rim (u 200° → 240°) and its third corner on the small rim at u 225°.

## Why (read and computed, not run)

`trimmed::walkable` admits every cylinder or cone face of two rims and two rulings (or one rim and an apex): it reads no half-angle and no rim ratio. In the cone's development (radius = slant distance s, angle = u·sin α) the large rim's chord of chart width w passes the apex at s₂·cos(w·sin α / 2). A small-rim point lies beyond that chord, so its triangle is wound against the face, when s₁/s₂ = r₁/r₂ > cos(w·sin α / 2). Here r₁/r₂ = 0.95 and cos(40° · 0.981 / 2) = 0.942: any large-rim piece over 37.1° folds when the walk sets a small-rim point near its middle. `ruled_walk::Rows::walk` does that whenever the two rims' counts differ. On rims with matched points the third corner sits at a chord's end and never folds. The width this reads goes to 0 as r₁/r₂ → 1, so no N cures it: the fold rides on the two rims' chord counts disagreeing.

The trace also built a split-edge witness (`Body::split_edge` on both rims: small rim at 40° and 42°, large rim at 44°; h 0.02, r₁ 0.9) that refuses the same way at δ 1e9 and 0.1.

## The same boundary on a flat ring (2026-12-08, trace 7a)

The polygon (0.5, 0), (0.95, 0), (0.95, 0.3), (1, 0.3), (1, 0.5), (0.5, 0.5) revolved a full turn puts a flat annulus between rims of radius 0.95 and 1. On main `72fd64ee6` (N = 8), it refuses **`Triangulation`** on the annulus at δ 0.0728 and 0.075, raised in `planar::triangulate_chart` where `try_add_constraint` answers empty. The rims there are a 9-gon and an 8-gon, and three of the 8-gon's points lie outside the 9-gon: the two loops cross. The rims' counts differ at 15 other δ of a 40-point sweep without crossing (an n-chord rim of radius 1 reaches inside 0.95 only for n ≤ 9). So the defect is the boundary: two rims chorded independently can cross, whichever lane meets them. The walk reads the crossing as a fold, the planar lane as a crossing constraint.

## Not measured

Whether the chart lane would mesh the face (forcing it off the walk is a source edit), and which hosted suite rows hold a frustum shallow enough to reach this.

## Band (the orchestrator, 2026-12-08)

P1, where the traces' lane filed it at P2. The shape is an everyday one: a small chamfer or step on a turned part has rims whose radii are within a few percent, which is the condition above. The refusal is typed and loud, and it needs the two rims to take different chord counts over pieces wider than the bound, so it is met in narrow windows of a coarse δ (one δ in a sweep of 40 here); that is what keeps it from P0. It stands in the way of a smaller N (`how-few-pieces-a-turn-the-angular-cap-can-allow`): wider pieces pass the bound on more frustums.
