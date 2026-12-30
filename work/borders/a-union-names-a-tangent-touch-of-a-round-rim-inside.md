---
id: a-union-names-a-tangent-touch-of-a-round-rim-inside
kind: issue
title: A union names the touch of a member's edge on another's round rim Inside, where the edge is outside on both sides
status: open
opened: 2026-12-30
priority: P1
cost: M
---

A post of radius 0.3 about (-0.3, -0.3), z 0.2 to 0.4, and on it a bar, x -0.5 to 0.4, y -0.1
to 0, z 0.4 to 0.6. The bar's bottom edge at y = 0 lies in the plane of the post's top and
touches its rim at (-0.3, 0, 0.4). On both sides of the point the edge is outside the post.

| | The vertex is named |
|---|---|
| `Union` of the two, cut out of a block | the edge's `Crossing` with the post's wall, `Inside` |
| `Assemble` of the two, cut out of the block, in every order | the same, `Outside` |

N2 defines the sense by where the edge lies on each side against the closed body the face
belongs to (`crates/editor-core/src/names/README.md`, "Vertices"), so it is `Outside`. The union
says a wrong side, in silence, and one point has two names by how its parts were put together.

The full scene (n132) has a second post, radius 0.2 about (0.2, -0.1), z 0 to 0.2, among the
parts, and the block x -0.8 to 0.5, y -0.5 to 0.8, z 0.1 to 0.6. Two more of 435 random scenes do
the same:

- n159: the plate x -0.6 to 0.5, y -0.4 to 0.2, z 0.2 to 0.4, and on it a post of radius 0.2
  about (0.2, 0), z 0.4 to 0.7. The touch is at (0.2, 0.2, 0.4).
- n479: the plate x -0.5 to 0.4, y -0.1 to 0.5, z 0 to 0.2, and on it a post of radius 0.2 about
  (-0.1, 0.1), z 0.2 to 0.4. The touch is at (-0.1, -0.1, 0.2).

Measured at `f64`. Not run: the union alone, with no cut. Not traced: a union reads the sense
from the pairwise judgements, inside where any says so.

## Done when

The union names the point `Outside`, and a test holds the union and the cut to one name there.
