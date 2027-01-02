---
id: a-corner-of-a-divided-face-refuses-where-a-solid-meets-it
kind: issue
title: Where a plane's face comes to one vertex as two faces, a solid that meets it there can end as a kernel bug, or refuse at the corner of a horn
status: dispatched
opened: 2026-12-29
priority: P1
cost: M
---

An operand with two faces of one plane that meet at one vertex (`touching` and
`beside_an_arc` of `crates/sweep/tests/a_boolean_where_a_face_touches_itself.rs`). Two
of the scenes there do not build at that vertex, each for a cause of its own. Neither is
new: of the six orders in which each operand's three members can be united, four gave
the two faces, and these refusals, before the booleans divided a face that its boundary
cuts apart (`boolean/cut_apart.rs`). The other two gave one face of two regions, on
which more of the operations built. All six give the two faces now.

**A wedge through the corner** (`touching(7.0, 2.0)`, and the wedge of
`a_wedge_across_the_vertex_of_two_faces_builds_two_operations_of_six`):

| operation | |
|---|---|
| `a ∪ b`, `b ∪ a` | `ClassificationInvariant`, "two edges touching along a line are read at other than their two ends" (`touch_rows`, `boolean/mod.rs`) |
| `a ∩ b`, `a − b` | `Join`, "mekr: loops … belong to different faces" (`NotSameFace`) |
| `b ∩ a`, `b − a` | right |

Both read to a user as a fault of the kernel's, and are.

**A corner beside a horn** (`a_corner_at_a_horns_vertex_refuses`, three scenes): all six refuse `Escalated`, "whether a corner is straight or
folds back on itself is undecided: margin 5e-1 … a decided sign this decision cannot
use". The face's corner there is a cusp: its two edges leave along one ray and bend
apart. The corner is decided to fold back, and the sector reading has no answer for
one whose edges are curved.

**What the division cost and gave at such a vertex**, all 66 operations of the eleven poses of that file, each against a
build whose only change is that the face is left whole (measured on main `d2d914e4809`, before the division; volumes right
wherever one builds). Each scene is `a`, united from its three members in the order of its builder, and `b`; the left
operand is written first.

| scene | operation | whole | divided |
|---|---|---|---|
| a wedge through the corner | `a ∪ b`, `b ∪ a` | 0.2371527… | `ClassificationInvariant` |
| | `a ∩ b` | 0.0128472… | `NotSameFace` |
| a corner beside a horn: `beside_an_arc(corner([270, 360], [-30, 30], 0.5), corner([45, 135], [0, -60], 0.45))` | `a ∪ b`, `b ∪ a` | 3.1807356… | `Escalated` |
| | `a ∩ b`, `b ∩ a` | 0.1047380… | `Escalated` |
| | `a − b` | 3.0759975… | `Escalated` |
| | `b − a` | empty | `Escalated` |
| along a horn's ray: `beside_an_arc(corner([225, 360], [0, 30], 0.5), corner([0, 180], [60, 60], 0.45))` | `a ∪ b` | 3.2354472… | `Escalated` |
| | `b − a` | empty | `Escalated` |
| across the arc: `beside_an_arc(corner([180, 315], [0, 0], 0.5), corner([180, 225], [20, 20], 0.45))` | `a ∪ b` | 3.2483171… | `Escalated` |
| | `b − a` | 0.0079689… | `Escalated` |

13 lost. 11 gained: 6 that refused `RunBetweenVertices`, since the point has one vertex then and nothing runs between two,
and 5 that refused at rest. So leaving the face whole is no cure: an operand united in an order that gives two cycles
which touch had the two faces, and these refusals, before as well.

**A round peg against the wall of its pocket gives the cusp too.** A frame `[-2,2]²` with the hole `[-1,1]²`, z 1 to 2, a
lid over it to z 3, and a peg of radius ½ about (0.1, 0.5) in the hole: one solid. A block that fills the hole, a plate
flush under the lid, and a slab that ends in the lid's underside refuse `Escalated` as the horn does. What crosses the
peg between floor and lid, or goes past both, builds.

## Done

When the six operations of each scene build with the volumes that the rows' comments
give, or refuse with a sentence that is not a kernel bug's.
