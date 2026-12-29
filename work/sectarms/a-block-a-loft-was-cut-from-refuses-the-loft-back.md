---
id: a-block-a-loft-was-cut-from-refuses-the-loft-back
kind: issue
title: A cavity whose ridge lies in a face of the block, both its ends inside that face, refuses to be filled again
status: closed
opened: 2026-12-28
closed: 2026-12-29
priority: P0
cost: M
---

(Block less loft) ∪ loft refuses, where the loft reaches the block's face from
inside along an edge. It should give the block. The block is `x` −3 to 1.4,
`y` ±3, `z` −1 to 4, and the lofts are squares of these half-widths, a metre
apart from `z` 0:

| loft | degree | (block less loft) ∪ loft, and loft ∪ (block less loft) |
|---|---|---|
| 1, 1.4, 1 | 1 | `SectionLoopUndecided` |
| 1, 1.4 | 1 | `SectionLoopUndecided` |
| 1, 1.1, 1.4 | 2 | `SectionLoopUndecided` |
| 1.4, 1, 1.4 | 2 | `SectionLoopUndecided` |
| 1, 1.2, 1 | 1 | `ShellWitnessExhausted` |

The last loft stands clear inside the block, and is
`a-loft-wholly-inside-a-block-refuses-to-fill-its-own-cavity`. The other four refuse at
`loop_roles` (`crates/topo/src/boolean/join.rs`).

The same at ε 1e-9, 1.37e-12 and 1e-6, on the head of PR 11663, whose change
lets the first four be cut out at all. On main before it that cut refuses.

**It takes no spline wall, and refuses only where both ends of the ridge stand
inside the block's face.** The cube 0 to 4 on each axis, less a prism whose
section in `x`–`z` is given, united with that prism again, in either order and
at ε 1e-9, 1e-6 and 1.37e-12 alike, on main as well:

| section | over `y` | the union |
|---|---|---|
| (3, 1), (4, 2), (3, 3) | 1 to 3 | `SectionLoopUndecided` |
| (1, 3), (2, 3), (1.5, 4) | 1 to 3 | `SectionLoopUndecided` |
| (3, 1), (4, 2), (3, 3), (2, 2) | 1 to 3 | `SectionLoopUndecided` |
| the first | 0 to 4, −1 to 5, 0 to 2, −1 to 2 | builds |
| the first, its tip at `x` 3.5 or 4.5 | 1 to 3 | builds |
| the first, half of it put back (`y` 1 to 2) | | builds, and the other half then refuses |

A pocket, a clear cavity, a larger brick over the slit and a slab laid on the
face build too.

Why: the cavity touches the face along the ridge, which the face carries as a
slit, two edges on one line. On the tool, the section is that ridge opened into
two loops. One loop's regions are the tool's two walls, which lie flush on the
cavity's and read no side. The other has no region, only the opened edge, and
reads none either. `sliver_along_a_slit` answers there for a face of no area,
and here is no face. Traced on the planar poses; the lofts above are not.

## Closed

The loop that holds no area is read by the material about its chords: where two
wedges of the other solid leave a gap on either side of the tool's ridge, the
loop lies in the gap the tool does not fill, outside the other solid
(`crates/topo/src/boolean/join.rs`, `lies_in_a_gap`). A wall of a loft is read
there by the edge's image on its chart. Rows:
`crates/sweep/tests/a_cavity_with_a_ridge_in_a_face_is_filled_again.rs`, and
`a_spline_edge_lying_in_a_face::a_block_a_loft_was_cut_from_takes_it_back`.

Left, each on a row of its own: a ridge that is an arc
(`a-cavity-whose-ridge-is-an-arc-in-a-flat-face-refuses-to-be-filled`), the other
operations of the cavity and its tool
(`a-cavity-whose-ridge-lies-in-a-face-refuses-its-own-tool`), a loft wholly inside
the block (`a-loft-wholly-inside-a-block-refuses-to-fill-its-own-cavity`), and the
two parts of a loft cut at its ring's face
(`the-two-parts-of-a-loft-cut-at-its-rings-face-refuse-to-unite`).
