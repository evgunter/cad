---
id: a-shallow-frustum-walks-into-a-fold
kind: issue
title: a shallow frustum whose rims take different chord counts refuses FoldedTriangle on the walk at N = 8
status: closed
opened: 2026-12-08
priority: P1
cost: M
refs: [8761, 9312]
branch: tesslane/chord-lens-cut
pr: 9312
closed: 2026-12-15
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

Two designers weighed this row and `a-thin-torus-less-a-box-folds-past-its-rim-chord` together over fifteen rounds and agree (`docs/DESIGN-FORK-LOG.md`, row 8761). The answer first agreed after six rounds was reopened by the lane's measurements (7e, 7g, 7h) and three of its sentences changed; the one agreed after eleven had its reason for the chord pass changed by the lane's count (7i); what follows is the final one. The mesh draws a rim as chords; the sliver between a chord and its arc, the chord's *lens*, is inside the face's chart and outside the mesh's boundary, and nothing in the mesher represents it. The cure adds to two ratified `[mesh.sizing]` bullets, so it waits on Ev (`design: true` until PR 8761 is answered):

- **The chord pass** (this is the frustum's cure). On a plane, cylinder or cone face, a boundary point in the lens of a chord of the same face (read in space: the triangle of the chord and the point is wound against the face by the one fold read; the nearest point of the chord's own arc, its foot, is strictly inside the arc, with the point on the face's side of the arc there) gives that chord a point at such a foot, until none stands in a lens; every face is read against the same chords and the cuts of a round are applied together. The reason, as signed: on a plane such a point means the chorded boundary crosses itself or its loops no longer nest as the face's do, so no triangulation of it is the face's; on a cylinder or cone the chord leaves the surface, and its triangle with the point is wound against the face even where the unrolled boundary does not cross (the frustum at height 0.0231 refuses with a strict fold, and its unrolled chords cross only below 0.0228). That the rule names these three surfaces is a measurement, said as one in the text and held by no row yet. "Past a chord with its foot inside" was not enough: read on the straight chord it fires across a plain cylinder at an odd chord count, and read on the whole curve it fires on a dovetail slot's corner (both computed by a designer, not run).
- **The lattice node** (this is the torus's cure). A lattice node that a fold joins to two boundary points is taken out for good and the face triangulated again; no point is added. Only a lattice node: a point the fold cure or the δ correction added comes back when taken out, and the two cycle (7h: 21 of 48 pole cells regress).
- **Every other fold keeps the centre cure and its refusal**, a fold of boundary points alone included (7h: 70 of 102 folds on the faces that take rounds today are of that kind, and the cure mends them). The at-once refusal of such a fold is withdrawn.

Measured (7i, the lane, no cut built, the test read in space; tables in `how-few-pieces-a-turn-the-angular-cap-can-allow` and PR 8761's body): over `mesh`'s ci set at eight pieces a turn (7,418 faces) and at five (7,288) the test fires on four boundary points, all on the thin D prism a ci row holds to a refusal, and on no plane, cylinder or cone face that meshes right; on the added bodies it fires on the frustum, the flat ring, the filled hole and a disc less a rod tangent inside its rim (exact ties), and not on a plain cylinder, a plate with a round hole, or a dovetail plate, plain or crowned (where the nearest-point test alone does fire). With the chords cut by hand where it names, the flat ring and the filled hole mesh clean. On torus faces, counted at five, it fires 1,369 times, nearly all on right meshes. Not read: the slow set, `sweep`, sphere faces, ci torus faces at eight. Not waiting on Ev, by both designers: the typed refusal of `a-hole-inside-an-outer-chords-lens-is-filled-and-nothing-refuses` (PR 8771), which the chord-pass rule then mends.

Left to the unit by both designers: the foot found by the arc's parameter and clamped to the arc, an end counting as an end exactly, and a tie between two feet; a row that pins the bodies the test must not fire on (the dovetails, a notched pipe, a plain cylinder, a plate with a hole), which is the row "held by no row" would then name; what becomes of `split_rulings::a_thin_d_prism_split_on_every_line_edge_refuses_as_its_split_caps_do`, the one ci body the test fires on; a cylinder and a cone face with a small hole in a chord's lens, and a steep oblique cut, counted before building; the slow set and `sweep` under the test; curved edges that are not conics; the budgets of the removal rounds and of the cut pass, and the cut pass's typed refusal; whether a correction tries its other free side once a point is barred; how a foot within rounding of a chord's end is decided (an aligned rim must not be cut by a rounding). To measure before building: the cuts made over the suites (none expected on a body that meshes today); the removal on the 12 faces that take fold rounds and on the 72-cell pole map; corrections left refused by a barred point; the cut pass on a planar face with two arcs bowing into it and at a tangent corner. Docs that change with the code: `FoldedTriangle`'s doc and Display text ("a finer δ may clear it" is untrue of the frustum), `trimmed.rs`'s census comment, "gets a point inside it" and "indices only grow", `chords.rs`'s "a pure function of", and `planar.rs`'s comment calling a crossing constraint "corrupt input geometry", which a valid ring reaches (trace 7a).

Not in the signed text, a designer's note with no witness body: the sphere may belong beside the three surfaces (computed on one meridian only).

## Ev's answer (PR 8761, 2026-12-14)

Ev asked for a picture on 2026-12-08 and, with it posted, answered: "thanks, those are super useful! this plan sounds good." So both additions to `[mesh.sizing]` stand as the diff has them, and this row builds the first: the chord pass's cut (branch `tesslane/chord-lens-cut`, stacked on the branch that carries the README text, so the text and the code land together). What "Weighed" above leaves to the unit is its to settle and report. The lattice node is built beside it by `a-thin-torus-less-a-box-folds-past-its-rim-chord`.

## Closed (2026-12-15, PR 9312, landing through PR 8761)

The chord pass cuts a chord whose lens holds a boundary point of its own face (`crates/mesh/src/lens.rs`), and the frustum of this row meshes: `lens::tests::a_shallow_frustum_meshes_once_its_chords_are_cut_at_the_feet` holds it. What the cut was not exercised on has its own row, `the-chord-lens-cut-is-unexercised-on-these-shapes`. The log entry of this date has the reviews and the rulings.
