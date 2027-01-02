---
id: two-ray-roots-with-no-side-read-are-ordered-by-their-spans
kind: issue
title: Two crossings of a ray that no carrier orders, a spline's root and a cone's in band of its apex, are ordered by their spans alone
status: open
opened: 2026-12-27
priority: P2
cost: M
---


`crates/topo/src/solid_contain/along.rs` reads which of two crossings a
ray makes first off their carriers, and divides by no incidence. Two
crossings that neither say anything of the other are left to their spans:
each is its advance, widened by the charge it was offered with, and the
two are ordered where the spans are past the band apart
(`OnSurfaces::before`, its last arm). These have no carrier to ask:

- **a spline's root.** The carrier has no residual, so nothing says how far
  a place stands off it. Its span is the bracket the root was closed in;
- **a cone's root whose side is not read**, in band of the apex or met at
  an incidence in band. Its span is the quadratic's charge
  (`line_quadric::ConeCharge`).

**What a wrong order would take.** Beside a plane, a wall, a sphere, a
torus or a cone with its side read, the other carrier is asked, so both
of the two have to be of the list. The later one has to be placed first by
more than the band and its span, so its span has to hold less than the
ray's rounding over its incidence there. A cone's root of the list reads
nothing if the count comes to it, so it can only be passed over. That
leaves two spline faces, or a spline and such a cone root, met closer
together than their roots are placed: a thin edge between two spline
faces, met nearly along it.

No wrong answer is known, and none was looked for by a draw.

## What would close it

- A draw of a thin wedge between two spline faces, as
  `near_parallel_rows::past_a_wedges_edge` draws one between planes,
  against the exact side.
- Where it finds one: a spline's distance off its own patch near a root,
  read as the analytic carriers' residual is.

## 2027-01-02: a leg's crossings are not this

A leg of a region door (`region.rs`, `Crossings::closest`) is ordered by spans alone too, on every surface, and a shallow crossing's span says nothing of the residual's rounding over the slope. It reads no wrong side by it. Drawn on a sphere's faces: a leg that crosses one edge at a slope of 1e-6 to 0.1 and another 0.3 to 1e4 ε along, beside the corner where they meet, in both orders, at 1e-6, 1e-9 and 1.37e-12: 39,012 paths a seed, two seeds, 0 wrong.

- A shallow crossing beside a corner is joined to the corner by its run, so both edges' crossings stand at one point and the path is set aside.
- Take the joining away, and 247 crossings are reported on the wrong side of the other edge's. Still none reads a wrong side. The shallow edge leaves the corner one way and keeps within the rounding of the leg over the whole stretch its crossing may be displaced by, so the side it gives is the same wherever on it the crossing is placed.

No cone is read there: a leg meets an edge on the leg's plane, on the edge's plane, or on a sphere (`curve_pair::on_surface`). So the two crossings above are what is left of this row.
