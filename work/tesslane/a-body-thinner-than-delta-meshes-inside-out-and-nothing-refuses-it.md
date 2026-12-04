---
id: a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it
kind: unit
title: A body thinner than δ meshes as one sheet counted twice: tessellate returns Ok with a mesh of zero or negative signed volume, check_volume's bound is vacuous there, and the export gate reverses every facet
status: review
opened: 2026-11-23
priority: P1
cost: M
branch: tesslane/shell-sign-at-export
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

## Dispatched as a unit (2026-12-04)

Tier: single review, FULL (a new public check and a new refusal at an export door: the claims are that the check reads each shell's sign soundly, with no ε and no δ, and that no body that exports correctly today is refused). Letter: M. Branch `tesslane/shell-sign-at-export`.

The build is the "Owed to close it" list above, with what Ev's answer asks: the refusal is ONE typed call in the export path, on the one public check, and nothing in `tessellate` or the viewer's path calls it. Stage 1 is a short measurement before the build: where the export path is (which door holds both the body and the mesh), what it does today with this row's table, and how many bodies of the suites and of PR 7573's class it would refuse at which δ.

## Built (2026-12-04, `tesslane/shell-sign-at-export`)

- **The check**: `mesh::validate::check_shell_signs(&Body, &Mesh)`, with
  `shell_volumes` beside it. A shell's triangles are its faces' patches;
  its volume is held against the rounding of its own sum (the positions'
  allowance times the shell's mesh area, and one allowance at the sum of
  the terms' magnitudes, the fold's rounding carried). The body stores no
  outer/void designation and `topo`'s reader of it asks ε, so the sign
  owed is read off the solid's shell count and the mesh: a solid's only
  shell is positive, and among several the largest in the mesh is the
  outer one. Two refusals, typed apart: `Unresolved` and `Inverted`.
- **The door**: `stl::solid_boundary(&AtRestBody, &Mesh, delta)`, the
  check's one caller, refusing `stl::NoInside` with δ. The tour,
  `demos/wild` and the acceptance example go through it. Python does not
  (`work/pydoor/python-to-stl-writes-a-mesh-with-no-inside-and-keeps-no-body-to-ask.md`).
- **The docs and the two rows**: as owed above. `reach_probes::geometry`
  reads the sign on every mesh it is handed; the bored-ball row holds its
  eight cells with no inside to everything but volume and to `Inverted`.

**Measured through the check, default ε.**

- This row's table on main `2ec9e86dd9` (seam split at 0.5): sign −1 is
  negative at δ 3, 1, 0.3 (64 triangles, −0.0715) and 0.1 (88, −0.0390),
  and positive from δ 0.05 down (+0.099 to +0.133); sign +1 is positive
  at every δ (+0.028 at δ 0.3 the least). The check refuses the four
  negative cells, and admesh reverses every facet of exactly those.
- **An at-rest body the door refuses** (found by the review of PR 8233):
  a rod of radius 1 over z 0 to 1, less a 16-gon prism of circumradius
  0.99 over z 0.01 to 0.99, built by `extrude` and `topo::subtract`: one
  solid, two shells, a wall 0.01 thick. At δ 10⁹ (the viewer's probe), 3,
  1, 0.3 and 0.1 the outer cylinder meshes as an octagonal prism
  (+2.82843) and the cavity is exact (−2.94053): the whole is −0.112, the
  check answers `Inverted` on the cavity's shell, and admesh reverses all
  88 facets. At δ 0.03 and below it passes (+0.097 and up). A 32-gon at
  0.995 is refused at δ ≥ 0.1, a 64-gon at 0.999 at δ ≥ 0.03. It is the
  door's row (`crates/stl/tests/solid_boundary.rs`).
- Of this row's own bodies none reaches the door: the split ball does
  not finish, and `tessellate` refuses the unsplit one `OverusedSide` at
  the δ where the split one has no inside. Lenses of two unit balls 1.9
  to 1.999 apart and caps 0.05 and 0.005 high pass from δ 1 to 0.001.
- Meshes returned across the suites, and refused: `mesh` (whole suite)
  13,521, 41: the 8 split-ball cells, 2 of the hand-built two-face lens
  of `faces_that_bound_no_region` (volume exactly 0, unresolved), and 31
  of bodies a row reverts to their void. `stl` 494, 0. The tour 96, 0.
  `sweep` 2,583 from 229 of its 651 meshing tests, 0 (the run was
  stopped there).

So the question left open above ("if the measurement shows no sign
failure at the viewer's probe or down its fit ladder, whether the read
could move into `tessellate`") is answered: no. The thin-walled rod, an
at-rest body, has no inside at the viewer's probe δ, and a read inside
`tessellate` would refuse it there.
