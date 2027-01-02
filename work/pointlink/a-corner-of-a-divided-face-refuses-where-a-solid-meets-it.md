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
`a_wedge_across_the_vertex_of_two_faces_builds_three_operations_of_six`):

| operation | |
|---|---|
| `a ∪ b` | right |
| `b ∪ a`, `a ∩ b`, `a − b` | `Join`, "mekr: loops … belong to different faces" (`NotSameFace`) |
| `b ∩ a`, `b − a` | right |

Until `cleavetail/touch-own-wall` the unions both refused `ClassificationInvariant`, "two
edges touching along a line are read at other than their two ends". A touch is read by
all of each solid at the point now (`recl::line_sheets`), so one builds, and the other
gets as far as the join's refusal.

What is left reads to a user as a fault of the kernel's, and is.

**A corner beside a horn** (`a_corner_at_a_horns_vertex_refuses`, three scenes): all six refuse `Escalated`, "whether a corner is straight or
folds back on itself is undecided: margin 5e-1 … a decided sign this decision cannot
use". The face's corner there is a cusp: its two edges leave along one ray and bend
apart. The corner is decided to fold back, and the sector reading has no answer for
one whose edges are curved.

## Done

When the six operations of each scene build with the volumes that the rows' comments
give, or refuse with a sentence that is not a kernel bug's.
