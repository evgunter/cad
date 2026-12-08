---
id: a-shallow-frustum-walks-into-a-fold
kind: issue
title: a shallow frustum whose rims take different chord counts refuses FoldedTriangle on the walk at N = 8
status: open
opened: 2026-12-08
priority: P1
cost: M
design: true
refs: [8761]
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

## Weighed (2026-12-08): the cure, design fork 11, `[ev]` PR 8761

Two designers weighed this row and `a-thin-torus-less-a-box-folds-past-its-rim-chord` together over eleven rounds and agree (`docs/DESIGN-FORK-LOG.md`, row 8761). The answer first agreed after six rounds was reopened by the lane's measurements (7e, 7g, 7h) and three of its sentences changed; what follows is the final one. The mesh draws a rim as chords; the sliver between a chord and its arc, the chord's *lens*, is inside the face's chart and outside the mesh's boundary, and nothing in the mesher represents it. The cure adds to two ratified `[mesh.sizing]` bullets, so it waits on Ev (`design: true` until PR 8761 is answered):

- **The chord pass** (this is the frustum's cure). On a plane, cylinder or cone face, a boundary point in the lens of a chord of the same face (the triangle of the chord and the point is wound against the face by the one fold read; the nearest point of the chord's own arc, its foot, is strictly inside the arc, with the point on the face's side of the arc there) gives that chord a point at such a foot, until none stands in a lens; every face is read against the same chords and the cuts of a round are applied together. Those faces unroll flat, so such a point means the chorded boundary crosses itself or its loops no longer nest as the face's do. "Past a chord with its foot inside" was not enough: read on the straight chord it fires across a plain cylinder at an odd chord count, and read on the whole curve it fires on a dovetail slot's corner (both computed by a designer, not run).
- **The lattice node** (this is the torus's cure). A lattice node that a fold joins to two boundary points is taken out for good and the face triangulated again; no point is added. Only a lattice node: a point the fold cure or the δ correction added comes back when taken out, and the two cycle (7h: 21 of 48 pole cells regress).
- **Every other fold keeps the centre cure and its refusal**, a fold of boundary points alone included (7h: 70 of 102 folds on the faces that take rounds today are of that kind, and the cure mends them). The at-once refusal of such a fold is withdrawn.

Being measured (7i, the lane): with no cut built, the boundary points the lens test fires on over the suites and on bodies that tell it from the nearest-point test; none is expected on a face that meshes right today. Not waiting on Ev, by both designers: the typed refusal of `a-hole-inside-an-outer-chords-lens-is-filled-and-nothing-refuses`, which the chord-pass rule then mends.

Left to the unit by both designers: where "nearest" and "the face's side of the arc" are measured on a cone or cylinder (they read it as in the unrolling) and a tie between two feet; the budgets of the removal rounds and of the cut pass, and the cut pass's typed refusal; whether a correction tries its other free side once a point is barred; how a foot within rounding of a chord's end is decided (an aligned rim must not be cut by a rounding). To measure before building: the cuts made over the suites (none expected on a body that meshes today); the removal on the 12 faces that take fold rounds and on the 72-cell pole map; corrections left refused by a barred point; the cut pass on a planar face with two arcs bowing into it and at a tangent corner. Docs that change with the code: `FoldedTriangle`'s doc and Display text ("a finer δ may clear it" is untrue of the frustum), `trimmed.rs`'s census comment, "gets a point inside it" and "indices only grow", `chords.rs`'s "a pure function of", and `planar.rs`'s comment calling a crossing constraint "corrupt input geometry", which a valid ring reaches (trace 7a).

Not in the signed text, a designer's note with no witness body: the sphere may belong beside the three surfaces (computed on one meridian only).
