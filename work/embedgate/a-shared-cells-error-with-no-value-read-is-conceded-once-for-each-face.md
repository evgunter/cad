---
id: a-shared-cells-error-with-no-value-read-is-conceded-once-for-each-face
kind: issue
title: Where a face's zero has no value read off a separator, each of the two faces still concedes the shared edge's error for itself
status: open
opened: 2026-12-28
priority: P2
---

## Finding

`one_spread` in `crates/topo/src/injective.rs` holds how far two faces' images of what they share lie past each other, across the separator, to one ε. It needs a value for each image. Where one has none, the pair is certified as before: each image is within ε of the edge, so the two could lie up to 2 ε past each other. The code names each case in the enum `Unread`:

| Case | When | A body known that is certified so |
|---|---|---|
| `CurvedGraph` | An image on a curved edge under that edge's graph, or under a graph that runs on along a next edge. Two faces read by one of two rims that they share are in it (PR 10264) | Yes, below |
| `Row` | A curve read by its enclosures alone, under any separator, as a cone's section by a plane near its apex, or a spline face's trim that is no coordinate line | Yes, one |
| `TorusUnderSphere` | A curve on a torus under a sphere through a shared circle | None in the fast sets |

A side on a straight edge always has a value, on a plane, a ruled wall or a spline.

@@MEASURED@@

## Next

- **`CurvedGraph`.** Where the two images are closed forms (a circle on a plane, a cylinder or a sphere), their difference from the edge's own circle is one too, its coefficients formed before any parameter is read, so the spread is read as tight as the data. For a spline edge, its net's difference from each face's image would have to be bounded over a piece.
- **`Row`.** A bound on `ψ` along the row that is not read off the box of the row's points.
- Refusing where no value is read would refuse every body in the table.
