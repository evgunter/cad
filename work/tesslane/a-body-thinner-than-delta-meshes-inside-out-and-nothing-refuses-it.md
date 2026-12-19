---
id: a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it
kind: issue
title: A body thinner than δ meshes as one sheet counted twice: tessellate returns Ok with a mesh of zero or negative signed volume, check_volume's bound is vacuous there, and the export gate reverses every facet
status: closed
opened: 2026-11-23
priority: P1
cost: H
branch: tesslane/mesh-boundary-read
closed: 2026-12-15
pr: 9299
---


Found by the designers weighing `the-mesh-cures-a-side-two-faces-can-both-make-three-ways` (2026-11-23), measured again by unit 4c's implementer on main and on PR 7096's head. It is main's, and PR 7096 neither makes nor cures it.

## What

A ball of radius 1.05 bored through at radius 1 is a shell 0.05 thick (volume about 0.137). Meshed at a δ larger than the shell is thick, its outer face and its bore lay the same chords between the same rim points, so the mesh is one sheet counted twice. `mesh::tessellate` returns `Ok`; `check_mesh` passes (every edge has two triangles by vertex id); `validate::signed_volume` is far from the body's and on half the cells NEGATIVE:

| seam split at 0.5, default ε | main `7691e4f872`: triangles, signed volume | PR 7096's head: triangles, signed volume |
|---|---|---|
| arc sign −1, δ 3, 1, 0.3 | 62, −0.0975 | 64, −0.0715 |
| arc sign −1, δ 0.1 | 64, −0.0087 | 88, −0.0390 |
| arc sign +1, δ 3, 1 | 62, +0.0975 | 64, +0.0715 |
| arc sign +1, δ 0.3 | 102, +0.0387 | 104, +0.0282 |
| arc sign +1, δ 0.1 | 152, +0.0591 | 220, +0.1076 |

From δ 0.05 down both trees return +0.082 to +0.117. Two reviewers of PR 7096 measured the same cells apart and agree. One of them also found the sign depends on where the body sits: at sign −1 and δ 0.1 the body is negative on both trees unplaced and under the implementer's oblique placement, and positive on both under that reviewer's own oblique rigid map (+0.082 on main, +0.052 on the head). The unsplit body refuses `OverusedSide` at these δ on both trees.

Written as STL, the negative meshes have every facet reversed by admesh, which the nightly export gate (`scripts/check_admesh.sh`) fails.

## Why nothing refuses it

- `[tolerance.chordal]` promises distance: every point of the mesh within δ of the surface. A sheet lying between two faces closer together than δ keeps that promise for both.
- `[mesh.winding]` is read one triangle at a time against its own face.
- `validate::check_volume` allows `δ · area`, which at these δ is larger than the body's whole volume. `split_rulings::a_walked_face_whose_neighbour_holds_both_rims_shares_no_edge` and `reach_probes::geometry_enclosing` therefore pass a mesh turned inside out.
- `validate::signed_volume`'s doc calls positive volume "the global orientation invariant" of an outward-wound closed mesh. No check holds it.

## What is known about a cure

On these cells, splitting the collapsed side in BOTH faces at a point of each face's own surface returns +0.078 to +0.092 on every cell and passes admesh (three designers, measured apart); splitting at the chord's midpoint leaves zero volume whose sign is rounding's. That split is the unit `the-mesh-cures-a-side-two-faces-can-both-make-three-ways` specifies, before Ev. It was measured on this one family; nothing proves positive volume for every body thinner than δ.

## What closing it takes

Decide what `tessellate` answers for a body thinner than δ: a mesh with the body's sign (and by what cure, on which families), or a typed refusal naming δ against the thickness. Then a check that holds it: `check_volume` with a bound that is not vacuous there, or a sign read where the patches join.

- 2026-11-23 — **Parked on the shared-side unit** (`the-mesh-cures-a-side-two-faces-can-both-make-three-ways`, decided by Ev on PR 7485 and dispatched). That unit's split is the one cure measured on these cells, and Ev chose it over the alternative that leaves zero volume ("allowing zero volume sounds annoying"). When it lands: re-measure this row's table and the families it did not cover, then decide what holds the sign (a `check_volume` bound that is not vacuous past the wall's thickness, or a read where the patches join).

## What `tessellate` answers, and what closes this row (2026-11-23)

Weighed by three designers apart and reconciled in three rounds, on what the review of PR 7573 found: a thin cap whose two faces triangulate the same rim points with different diagonals comes back as the plane disc twice, where the base returned 0.73 of its volume through a rule that read the neighbour.

- **`tessellate` owes distance and a closed manifold, not volume** (`crates/mesh/README.md`, the promise and `[mesh.winding]`). A mesh of a body thinner than δ that encloses nothing is a correct answer. "Thinner than δ" has a sharp form: δ times the body's area reaches its volume, which is where `validate::check_volume`'s bound stops saying anything.
- **The sign is read per shell, by a check that takes the body, where a solid is needed.** A void's shell is rightly negative, so the read needs the body's shells; the STL writer holds no body, so the export path that holds both calls it and refuses typed, naming δ. Not inside `tessellate`: the viewer tessellates every body at δ = 1e9 for its scale probe (`viewer::scene::SCALE_PROBE_DELTA`), and two faces closer than δ that share no point (a hollow ball's two spheres) give the join nothing to split.
- **What the mesh does to keep thin bodies open is PR 7573's**: a split's point is the foot of the side's straight midpoint on the face's own surface, and the join's census also acts where two faces each have a triangle built only from points they share. That removes the dependence of a thin body's volume on which diagonals two lanes happen to lay, where it can; it promises no volume.

**Owed to close it:** the per-shell check beside `check_volume` (signed volume with the shell's sign, resolved above the rounding of its own sum, the global twin of `resolved_normal`; no ε, no δ); the export path's typed refusal; `validate::signed_volume`'s doc, which calls positive volume "the global orientation invariant" of an outward-wound closed mesh and is false on the base's bored ball; `check_volume`'s doc, whose first-order argument fails exactly where δ reaches the body's thickness; the rows `split_rulings::a_walked_face_whose_neighbour_holds_both_rims_shares_no_edge` and `reach_probes::geometry_enclosing`, which pass a mesh turned inside out. Then this row's table and PR 7573's class re-measured through the check: how many bodies export refuses at which δ.

**Left open on purpose:** two sheets can cross while the net volume stays positive, so the sign is necessary for a solid's boundary and not sufficient. If the measurement after PR 7573 shows no sign failure at the viewer's probe or down its fit ladder, whether the read could move into `tessellate` is asked again here.


## Ev's answer (PR 7592, 2026-12-04), and what it leaves open

Ev took the recommendation: "ok sure, i think that works, though i'm not sure that refusing it at export is necessarily what we'll want in the long run (it's a little weird to have this be the only thing that is valid internally but won't export, which i think it is)".

So the page stands as PR 7592 wrote it, and the check and the export refusal above are what this row builds. The reservation binds how they are built: the refusal lives in one place (the export path's call of the one public check), typed, so that a later decision on what a body that is valid in the kernel but has no inside at this δ should do at export (refuse; export at a finer δ chosen for it; or something else) changes one call and no mesh. That later decision is not this row's, and it has no row of its own until someone has a body that wants it.

What the sign check does not catch, measured in PR 7573's delta review and said to Ev before the answer: a thin cap clipped by a third face comes back closed, positive and within δ at a few percent of its volume (113 of 2,048 cells under half of main's volume, the worst at 1.4% where main has 78%), at a δ ten or more times the cap's height. Whether the join keeps such caps open is PR 7573's measurement, and no promise of this page.

This row no longer waits on the join's split: the check and the refusal read a returned mesh and a body, whatever the join did.

## Evidence: a second family, a thin ring (2026-12-06, TESSLANE, a review of PR 8331)

Found on that unit's base and on its head alike, so it is not that unit's.

The unit ball (`sweep::test_support::ball_poled_y(1.0)`) less a rod along z through its centre, of radius √(1 − 0.1²) = 0.99498743710662 (`profile::circle` on `SketchPlane::xy_at((0, 0, −2))`, extruded 4), `topo::subtract(ball, rod, Tol::witness())`. What is left is the ball's equatorial ring outside the rod: 0.2 tall, 0.00501 thick at the equator, volume π·0.2³/6 = 0.004188790.

`mesh::tessellate(&body, δ, Tol::witness())` at ε 1e-9, then `validate::check_mesh`, a directed-edge census, a 21-point sample per triangle against the body's surfaces, and the divergence volume Σ p·(q × r)/6 over the triangles as wound:

| δ | on main `23b86d3d7f`: triangles, volume | on PR 8331's head `45808492b7`: triangles, volume |
|---|---|---|
| 1e-1 | 946, **−0.005904940** | 394, **−0.004821415** |
| 2e-2 | 2116, 0.001015498 | 740, 0.001420135 |
| 5e-3 | 2056, 0.002188874 | 816, 0.002769615 |
| 1e-3 | 5600, 0.003676890 | 2744, 0.003806745 |
| 2e-4 | 17762, 0.004073748 | 11250, 0.004105512 |

In every cell the mesh is closed (every directed edge once and its reverse once), `check_mesh` is true and every sampled point is within δ of the body's surfaces (0.42 δ at δ 1e-1). At δ 1e-1 the signed volume is negative: the mesh, read as a solid, is inside out.

**Not established:**

The cause. The wall is 0.005 thick against a δ of 0.1, so the sphere face's chords can pass inside the cylinder face's, and each face can be within δ of its own surface and wound outward while the two cross; that would give this, and nobody has looked at the triangles, tested for self-intersection, or read which face carries the sign.

It bears on what says a mesh has an inside (PR 8244) as the bored ball above does. First step for this family: measure whether the two faces' meshes cross at δ 1e-1, and from which δ down they stop.

## Two volume rows that assert a measurement (2026-12-08)

Found weighing `how-few-pieces-a-turn-the-angular-cap-can-allow`. `split_rulings::a_shell_thinner_than_delta_meshes_split_or_unsplit` bounds the mesh's volume above by the body's (`1 + 1e-9`), which is not a relation a body with a bore has: at 6 pieces a turn the bored ball at δ 3 encloses 1.105 of it (run 47922529184). `snowman::a_cap_thinner_than_delta_encloses_its_volume` asks for at least half, by its own doc a relation measured on its cells, and a cap of height 0.05 at δ 1 encloses 0.236 at 6. Both rows are rewritten to what this row's answer promises when it closes; until then each is a pin on one sizing.

## Ev's answer (PR 8244, 2026-12-09), and what this row builds now

The shell-sign check PR 7592 decided is replaced. Ev, on the three rulings of `[ev]` PR 8244: "1. great! 2. (a) sounds good. i don't want (b) (except incidentally, if there's some "export part of this" thing; it's very weird for it to be conditional on overlap) 3. cool".

So this row builds `crates/mesh/README.md` `[mesh.boundary]` as it now stands on main:

- the read: per solid, every edge used as often one way as the other, every point off the mesh winding 0 or 1, and along each triangle 1 just behind and 0 just in front; exact, on the f32 coordinates a file holds, corners matched by coordinate; no ε, no body, no shell's role, no volume's sign;
- each patch names its solid and the mesh its δ;
- the STL writers take only a mesh that passed, by type, and refuse typed, naming δ and what failed; `tessellate` does not read it;
- a file of several solids that touch or overlap is written as it is. One file per solid is not built as a stricter form of that (Ev does not want an export that depends on overlap); it would only ever arrive as part of some general "export part of this";
- that the read refuses meshes admesh passes is accepted.

PR 8233 (`tesslane/shell-sign-at-export`) built the sign check and is not merged; its check and its door are what this replaces. The counts the read was measured against (14,131 meshes, by a prototype of an earlier wording that is in no tree) are in PR 8244's body and in `work/tesslane/log.md`'s 2026-12-04 entry; the unit re-counts on its own read.

## Closed (2026-12-15, PR 9299, `tesslane/mesh-boundary-read`)

`[mesh.boundary]` is built as Ev answered on PR 8244:
- **The read.** `mesh::read_bounds(&Mesh) -> Result<Bounds<'_>, Unbounded>` decides, in exact arithmetic on the positions as an STL file holds them (f32), whether each solid's triangles bound a region as the clause states it: every edge used as often one way as the other, every point off the mesh winding 0 or 1, and along each triangle 1 just behind and 0 just in front. It reads no ε, no body and no volume sign. `tessellate` does not call it.
- **The door.** `stl::write_binary` and `stl::write_ascii` take `&mesh::Bounds`, so a mesh that has not passed the read cannot be written, by type. A refusal is typed (`Unbounded`), names δ and what failed, and says a finer δ may separate the faces where that is true.
- **This row's bodies.** The bored ball and the thin ring at a δ coarser than their walls are refused by the read with winding −1 (`stl`'s families), and written at a δ that parts their faces.
- **The old understanding.** "Positive signed volume means outward" is gone from `validate`, the guide, the demos and the rows that held it; `check_volume` says where it is vacuous.

The `sweep` row `snowman::a_cap_thinner_than_delta_encloses_its_volume`, which older items cite, is now `snowman::a_cap_thinner_than_delta_bounds_a_region`: it asserts the read's verdict on each cell and no share of the volume.

Left open, each with its own item: the read's cost where many triangles meet one point or line (`the-boundary-read-is-quadratic-in-the-triangles-through-one-point-or-line`); exact arithmetic's several homes (`the-exact-arithmetic-has-two-homes-in-five-copies`); a touch that f32 narrowing turns into a crossing (`f32-narrowing-can-turn-a-touch-into-a-crossing`); an empty mesh passing (`work/export/stl-writes-a-solid-for-a-mesh-with-no-triangles.md`).
