---
id: a-touch-line-that-ends-inside-a-cylinders-face-is-not-cut-behind-its-end
kind: issue
title: A touch line that ends inside a cylinder's face is refused at the link: only a stored plane is cut behind the line's end
status: closed
opened: 2026-12-28
priority: P2
closed: 2026-12-29
---

## Finding

Where a touch line ends inside one of the two faces, the link cuts that face's
whole tangent plane at a second ray behind the line, and joins the two halves
again there (`crates/topo/src/link/README.md`, "A touch line that ends inside one
of the two faces"). `FaceSector::cut_whole_at` takes only a face on one stored
plane, since the join is by the stored surface (`rest::stitched`). A cylinder's
face refuses, and the body is told `BoundaryCrossesItselfUndecided`,
`Curved(Unreadable)`. The bodies are valid.

Both reviews of PR 12067 found it, through the unions at ε = 1e-9:

- a rod shorter than the bore it stands in, touching it along a ruling and
  joined on the far side: rod radii 0.5 to 0.7 in a bore of radius 1. The same
  rods as long as the bore build, at 0.5 and 0.9. One review has 0.9 and more
  refused by the Boolean first, and the other here;
- two parallel rods of unequal length, touching along a ruling and joined by a
  block: radii 0.5 and 0.5, and 1 and 0.5. Of equal length, the first builds.

## Next

Say what makes the two halves of a cylinder's tangent plane one sheet again at a
ray that is not a ruling of it. They are one by their stored surface and facing,
as a plane's are, and the ray opposite the line *is* the ruling, so the bend is
zero along it. What the second-order pairing asks of a sheet there is the open
part.

## Done when

The short rod in a longer bore finishes, and the same rod sunk past ε refuses.

## Built (`embedgate/a-line-ends-in-a-cylinder`)

- **A cylinder's face is cut behind the line too**, a plane and a cylinder by
  name (`link::FaceSector::cut_whole_at`). The ray it is parted at carries the
  face's own normal section along itself, so it need not be the ruling.
- **The two parts are joined again by the cut that both hold**
  (`link::Seam`, `rest::rejoined`), and no longer by one stored plane. The join
  at an open end (`rest::stitched`) is as it was, a plane's alone.
- Nothing else stood behind the refusal: the question certifies the bodies.

Rows: `crates/sweep/tests/a_touch_line_ends_inside_a_wall.rs`,
`census::line_end_on_a_wall_rows`, `link::touch_rows`.
