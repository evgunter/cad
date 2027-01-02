# Lengths: the contact rows, the cut, and what exists

Read on main at `1f0510fcf`, 2027-01-02. The work is
`work/lever/a-measure-is-read-where-its-faces-carriers-are-stored.md`, the rule
ERROR-DESIGN E3. "Run" marks what was run; the rest is from reading the code.

**In short.** E3 has a form for every row that an assertion says today, if one
question is answered: what an offset is measured *from* when `a` is an edge or a
vertex. PR 1 does not stand on it, PR 2 does. The work is six PRs.

## 1. The contact rows

The rows are `topo::DecisionSite` × `Relation`; today's answers are in
`checks::at_rest::saying`. `b from a` is `offset(b, from a)`.

| Row | Form | Against today |
|---|---|---|
| plane on plane, opposed or flush (`PlaneLadder`, census `ConformalPatch`) | `offset = 0`, in the order that reads | same |
| one curved carrier (`CarrierLadder`), plane, cylinder, sphere | `min offset = 0`, either order; all the offsets are 0 | same |
| tangent faces (`TangentWitness`), round or flat | `min offset = 0`, or `max` (below) | gains sphere with cylinder |
| tangent to a plane, `b` a cone or a torus | `min` or `max`, from the plane | gain, by REFS' read |
| `RimJunction`, cylinder and sphere | `min` or `max`; the extreme is the shared rim, so "in the face" has to count its boundary | gain |
| `MintedEdgesMeet` (`Meet` of two faces) | as the two faces' tangency or contact | same |
| vertex on a face (`VertexFusion`, census `VertexOnFace`) | `offset = 0`, vertex from face | same |
| line edge in or on a face (census `EdgeFaceOverlap`) | `min offset = 0`, edge from face | same |
| circular edge on a flat face (a rod's rim on a plate) | the same | gain: `Gap` refuses it |
| vertex on an edge, vertex on a vertex | `offset = 0`, **from the edge or vertex** | same, given the question |
| two edges crossing or along one line (census `EdgeEdgeCross`, `EdgeEdgeOverlap`) | `min offset = 0`, **from either edge** | same, given the question |
| `SplitOn`, vertex or line edge on the tool | `offset = 0` from the tool | same; gains a circular edge |
| `CoaxialSphere`, `SphereOnTorusAxis` | `offset(centre, from axis) = 0` | same |
| `CoaxialCylinderTorus`, `CoaxialTori`, `BatterySupportAxis` (`Coaxial`) | `offset(project(face, onto its axis), from the other axis) = 0` | same; a torus or cone face needs its ends along the axis |
| `CrossingCylinders` `AxesMeet` | `min distance(axis, axis) = 0` | same |
| `ArcOnFace`, `LineOnFace` | `offset(edge, from face) = 0` | sayable, and `saying` answers none |
| `CarrierJoin`, two line edges | `offset(edge b, from axis of edge a) = 0` | sayable, and `saying` answers none |
| `SmoothJoin` | `offset = 0` over its two faces, if flat | sayable, and `saying` answers none |

**Which end, for round faces** (run: `analysis/lengths/ends.py`, which samples
whole carriers at a touch). Some order reads `min = 0`, but for three poses that
only `max` says, in both orders:

- two hollow faces side by side;
- a hollow face nested in a larger convex one;
- a hollow round face on the material side of a plane.

In each the materials overlap by the touch, so these are rows of a boolean and no
rest. The mint tries `min` in both orders, then `max`. A cylinder nested in a
larger sphere has neither end, and no lane records that pair.

**Rows no form says.** All are loud and never refuse today, and stay so:

- `SameRadius`, `CoRuled`, `BatteryTurn`, `BatteryJoint`, `ProfileJunction`, a
  `Meet` of three cells or more, and a tool read through a role other than `Xy`.
- **A `Meet` where the edge goes on into the material** (`VertexFusion`, edge with
  edge or edge with face). Its offsets run from below 0 to above, so neither end
  is 0. `Gap` reads below 0 there, so nothing is lost. The row says only that
  the cells meet, which a `min distance = 0` would say, but DESIGN
  `[assertions.quiet]` keeps that from quieting a contact. I would leave it.
- A pair with no flat face where either is a cone, a torus or a spline, and a
  cell beside a curved face read as `a`
  (`work/atrest/gap-reads-no-curved-cell-below-a-face.md`). Same as today.
- Two large faces over a small overlap, which the item names. **An edge has it
  too**: a 1 m edge lying 1 mm over a face and leaning 2e-9 rad has a `min` of
  about −2ε at ε 1e-9. By arithmetic, not run. `Gap` has it too.

### The design finding: what is an edge or a vertex, carried on?

E3 defines `⟨a⟩` for a plane, an axis, a cylinder and a sphere. DESIGN's table
says that a contact of two edges is `min offset = 0`, so `a` is an edge there.

- **As its line** (a vertex as its point), the offset has no sign. Two crossing
  ridges pushed 0.01 into each other read +0.01, like two that are 0.01 apart.
  Two ridges that cross at a point and overlap beside it read 0.
- **As the wedge its two faces make** (a vertex as their cone), it has the sign
  that E3 asks for, "negative inside `a`'s material". `topo::link` reads this for
  `Gap` now, and `real_crossing_ridges_read_the_sign_in_both_seats` holds it.

**I would take the wedge and the cone.** Only then does `min offset = 0` say "they
touch and do not enter". Who wants the line writes `from axis of edge`, which
`PoseDef::Axis` already reads off a straight edge. The cost: a vertex from a
vertex is not the distance between two points, which `distance` says. PR 11282's
body says that an offset has no sign where `a` is a point; that stays true of a
point pose. It is one sentence in E3, so it is Ev's or yours to settle.

## 2. The cut

Each length has one word after each PR. A retired word is refused by name when a
file holds it, as `min_clearance` is.

| PR | What | Hard to change later |
|---|---|---|
| **1. Flat faces are read where the inner one is** | `gap` of two flat faces: the spread over the inner face alone, from its cover along the tilt, and the mean at its area centroid. `distance` of two flat faces is that number without its sign. No word changes | no: one review |
| **2. `offset`, `min offset`, `max offset`** | replaces `gap`, and the `distance` of anything from a plane. Faces, edges, vertices, planes; `b` may be several faces; a round face's end where its tangent line is decided in the face, else a refusal. Document, mint, viewer, Python, guide | **yes**: the file's words, the minted forms. Two reviews |
| **3. Axes** | `project`, an offset from an axis, `min distance` of two axes with its place. `distance` keeps two points. `axes_parallel` and the `coaxial` flag go | **yes**: the file's words, the lever over the session box. Two reviews |
| **4. `min distance` between parts** | replaces `clearance`; the tool offers the minted form over a found contact | **yes**: the file's words. Two reviews |
| **5. Round faces as they end** | the extreme on the boundary, and the viewer's pick of a whole wall | no |
| **6. Two rates** | both rates of a tied end, no `rss` where they differ, the stackup's lean mark | no; waits for ATREST's two-lane tangent |

- **Why 1 comes first.** It ends the refusals that depend on where a sketch was
  drawn, and needs no new word, since `gap(outer, inner)` already has a direction.
- **The leaning pins read 0 until PR 3.** That is the worse half of this P1, so 3
  could go before 2 if you prefer. Then `project` arrives with `offset` from an
  axis only, and `gap` stays beside it for faces.
- **Several faces have to come in PR 2, not 5.** A bore's wall is two halves, and a
  pin's tightest line lies over one. `gap` reads the whole carrier, so without
  this a pin in a bore that reads today would refuse on the wrong half.
- **Size of 2:** 84 files in `editor-core` name a measure type, 10 in `viewer`; 64
  uses of `MeasurePrimitive::Gap`, 149 of `::Distance`. No committed `.cad` file
  holds a `Gap`.
- **Other tracks' ground:** TALLY (`eval/measure.rs`), ATREST (`measure.rs`,
  `at_rest.rs`), CLEAR (`clearance.rs`), BIND and PYDOOR, and the viewer's four.

## 3. What exists

- **PR 11261: start afresh.** Keep its algebra (the stored separation plus the
  tilt's term, which is exactly 0 between equal directions), its document row
  (a cap over a 3-4-5 wall, drawn 0 to 1 m off), and the review's four document
  rows and two difference-quotient rows. Drop the ball, the corners' mean and the
  change to `carrier_pose`. It can be closed.
- **REFS' read, PR 11359** (`topo::query::offsets`, `plane_offsets.rs`): the least
  and greatest offset of a face, edge, vertex or body from a plane, each bounded
  from both sides. **PR 2 can take it as it stands**, and PR 3 too, since a stretch
  along an axis is the offsets from a plane square to it. It has nothing for
  offsets from a cylinder, a sphere, an axis or a wedge, and no mean.
  It is a draft, last touched on 2026-12-26, and conflicts with main. It should
  land before PR 2. PR 1 does not need it: at `Interval`, `max − min` would count
  the box's width twice, and the tilt's own spread is exactly 0 for parallel faces.
- **`diameter`** is its own word and stays.
- **An area centroid** of a face is not in the tree. PR 1 builds it: closed form
  over lines and arcs, a sum elsewhere.

## 4. Which items close where

| PR | Item |
|---|---|
| 1 | none; `work/lever/stored-reach-scalars-a-union-cannot-be-read-from.md` loses its flat half |
| 2 | `atrest/gap-reads-a-cells-carrier-beyond-the-cell` (E3 answers it: `a` is carried on); `atrest/gap-reads-no-curved-cell-below-a-face` in part |
| 3 | `stored-reach-scalars`, its `editor-core` half |
| 4 | `clear/a-clearance-claim-and-a-zero-gap-value-say-one-thing-two-ways`; `atrest/the-retired-min-clearance-refusal-names-two-seats-it-does-not-carry` |
| 6 | waits for `atrest/an-f64-dual-tangent-carries-left-and-right-slopes`, then closes the lever item |

- `tally/a-gap-to-a-leaning-edge-…` closed with PR 11282.
- Not closed by any of these: `atrest/a-length-at-zero-refuses-…`,
  `atrest/a-links-offset-on-its-boundary-…`, and
  `tally/measure-carrier-reads-drop-a-corruption-arm-into-a-class-word`.

## What I need

1. **The edge and the vertex as `a`**: the wedge and the cone, or the line and the
   point? Before PR 2.
2. **PR 11359 on main**, or leave to copy its read. Before PR 2.

PR 1 needs neither, and I am starting it.
