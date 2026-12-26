---
id: a-cone-face-near-its-apex-meshes-an-edge-of-four-triangles
kind: issue
title: a ringless cone face near its apex meshes Ok with an edge four triangles use: tessellate returns a mesh check_mesh refuses
status: closed
opened: 2026-11-14
priority: P0
cost: M
branch: tesslie/four-use-edge
closed: 2026-11-21
pr: 7198
---


Found by the review of TESSLANE unit 3 (PR 6960,
`a-curved-faces-domain-is-read-from-every-loop`), on its merge base and its
head alike: not that unit's change, and not a ringed face.

## What

`mesh::tessellate` returns `Ok` with a mesh `mesh::validate::check_mesh`
refuses `NonManifoldEdge { count: 4 }`: an edge of the mesh used by four
triangles. The bodies are T1's cone (`reach_probes`' T1: the revolve of
`[(0, 0), (1.2, 0), (0, h)]`, `h = 1.2 / tan(π/6)`, turned a quarter about
`y`) and its box `brick((0, 6), (0, 6), (−3, 3))` turned −50° about `z` and
moved so its edge sits at `(xf·s, h − 1.5·s, 0)`, which puts the box's cut
near the cone's apex for small `s`; the ops are the intersections, whose
cone face holds no ring.

Measured (`Tol::witness()`, both trees):

| `s` | `xf` | op | δ | answer |
|---|---|---|---|---|
| 0.03 | 0.5 | A ∩ B, B ∩ A | `5·10⁻³` | `Ok`, `check_mesh` `NonManifoldEdge { edge: (7, 11), count: 4 }` |
| 0.03 | 0 | B ∩ A | `2·10⁻²` | the same class |
| 0.01 | 0 | A ∩ B | `2·10⁻²`, `5·10⁻³` | the same class |
| 10⁻³ | 0 | A ∩ B, B ∩ A | `2·10⁻²`, `5·10⁻³`, `10⁻³` | `NonManifoldEdge { edge: (10, 14), count: 4 }` |

Pinned for the first row by `reach_probes::a_ringless_cone_face_near_its_apex_meshes_sound`.

`tessellate` does not run `check_mesh` (its doc says so), so a caller that
does not run it gets a mesh that is not a closed manifold.

## Its class

One step up from `two-faces-cutting-one-ear-of-a-shared-chord-chain-leave-a-four-use-edge`:
the same pocket with a diagonal in place of the ear's short side.

## The cause (measured by the lane that owns the cone arm, on five cells; not re-verified here)

The body is sound: `at_rest` passes, and the mesh passes `check_volume`.
The four-use edge joins two points of one shared ellipse chord chain that
are not neighbours on it (four or five chord steps apart). The plane face
across that chain has no interior points, so its triangulation uses chords
of the chain freely, and it uses that chord as an interior edge; the cone
face, one or two lattice cells across, uses the same chord as an interior
edge between two of its lattice points. No triangle is made twice and none
sits on three consecutive chord points, so the trimmed lane's ear test
cannot fire. Over a 288-mesh grid of that builder every failure is one edge
used twice by a plane patch and twice by the cone patch.

## What PR 6965 cures, and what it leaves

**Cured: the cone arm.** A trimmed cone face keeps no triangle side that a
single neighbouring face holds both ends of, unless the ends are neighbours
on their loop of the trim polygon (`mesh::trimmed`, `faces_across` and the
shared-side cure in `attempt`): the triangle's inside point is inserted and
the face rebuilt, as for an ear, and the round budget's refusal is
`BoundaryEar`. Every loop of the face is read, a ring as the outer loop.
Over the 288-mesh grid of this builder (s `0.6 … 1e-3` × xf
`0.5, 0.8, −0.5, 0` × both ∩ orders × δ `2e-2 … 5e-4`): 52 non-manifold
with the arm reading the ear alone, 0 with the rule, no refusal. Over all
six ops of the same poses at δ `2e-2, 5e-3, 1e-3` (432 meshes, 2026-11-16,
ringed cone faces included): 0 non-manifold. Pinned by
`reach_probes::a_cone_sliver_between_two_plane_faces_meshes_manifold` and
`a_ringless_cone_face_near_its_apex_meshes_sound`.

**Left: the other arms.** They still read the ear alone. Measured
2026-11-14 on slivers of a rod, a ball and two torus shells against a tilted
box, δ `2e-2 … 1e-3`:

| arm | meshes | non-manifold | accepted trimmed faces | faces keeping a side one neighbour holds both ends of |
|---|---|---|---|---|
| cylinder | 120 (3 more refuse `Triangulation`) | 12 | 180 | 14 |
| sphere | 108 | 1 | 174 | 5 |
| torus | 8 | 0 | 12 | 0 |

All 13 non-manifold meshes hold such a face. The builders: `rod(r, 0, 2)`,
r `1, 0.2`, against `brick((0,6),(−3,3),(−0.4,0.4))` moved to
`(r·(1 − s), 0, 1)` and turned `0.3` or `0.05` about `y`, s
`0.5 … 1e-3`, ∩ and ∖; the unit ball against a half-space brick turned
`0.3, 0.8, 1.3` about `y` with its top `h = 0.5 … 1e-3` under the pole,
∩ and ∖.

**Left: the census at the fold**, the backstop the ear row names: nothing
yet turns such a mesh into a typed refusal on a lane the rule does not
reach (the other analytic arms, the NURBS arm, the curved lane).

**A gap in the rule, read and not witnessed.** `faces_across` knows a
neighbour by a shared edge. A third face that holds both ends of a side but
meets the cone face at those two corners only, with no edge between them
on the cone face's loops, is not in the map, and its triangulation could
join the same two points. No body in the grids above has one.

## What is owed (not chosen here)

- The cone arm's part is cured (above).
- Lane-wide, the same side can be kept by a trimmed cylinder, sphere or
  torus face, by the NURBS arm and by the curved lane. The ear row's "what
  is left" names the backstop that would turn every such mesh into a typed
  refusal on every lane: a census of triangle uses across patches where
  `tessellate` joins them.

## Closed (TESSLIE, PR 7198, 2026-11-21)

The class is closed at two layers:
- **The shared-side rule on every trimmed arm** (cylinder, sphere, torus, spline), from one home in `trimmed.rs`. A kept triangle side that joins two non-neighbouring polygon points which the face across their edge also holds gets a point inserted inside it; where the retry budget leaves it, the face refuses `UnclearedSharedSide`. The separate ear test retired, since the rule covers every ear a neighbour can cut.
- **The census at the fold** (`tessellate::joined`, every profile, ids and counts only). A side used more than twice per chord carrying it refuses `OverusedSide`. So no lane, curved, planar, memo replay or a future arm, returns such a mesh as Ok.

Measured over two independent main-vs-branch grids in review: every change is NonManifold or Folded → Meshed, and nothing that meshed now refuses. Pinned by the cone, rod-sliver, ball and crossing-rod rows in `reach_probes`, and by `side_census::*` (the wiring row included).

Follow-ups:
- `the-patch-memo-key-misses-the-faces-across-a-trimmed-face` (P1): two designers agreed on the fix.
- `the-shared-side-rule-on-the-spline-arm-has-no-witness` (P3).

Tour frames were not re-rendered on this PR, because the render lane is red on main for nist_ftc_09. The nightly re-baselines them.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
