---
id: a-cone-rulings-direction-is-rounding-near-the-apex
kind: issue
title: A cone's ruling through a point near the apex takes its direction from the point less the apex, so its rounding tilts it out of its own plane and a debug build panics
status: closed
opened: 2026-12-23
closed: 2026-12-24
pr: 10170
priority: P2
cost: C
---


Found by the review of PR 9896 with a random probe; reproduced and measured in its fix pass.

**What happens.** `SurfaceCurve::ruling` (`crates/geom-brep/src/curve_pair/on_surface.rs`) takes a cone ruling's direction as `start − apex`, scaled to a unit, with `start` read by `surface.eval`. The rounding of `start` is that of the model's coordinates, so near the apex the direction is off by about that rounding over the slant. At coordinates near 0.3 and a slant of 2e-8 it is past `2⁻³⁰`, and `SurfaceCurve::plane_surface` (`on_surface.rs:968`) panics in a debug build: "a curve's seam or direction lies in its own plane". The path is `cell_region` → `ruled_face_containment` → `region::walk` → `region::landings` → `OnSurface::across`. `SurfaceCurve::from_apex` forms its direction the same way.

**The face, written out** (ε 1e-9). A cone of half-angle 0.5, its apex at `(0.3, −0.2, 0.1)`, its axis `(2, 3, 6)/7` and its zero azimuth `(3, −6, 2)/7`. The face is the chart rectangle of azimuths 0.25 to 1.25 and slants 1e-6 to 1e-3, every edge the cone's section by a plane. The cell is the one point at azimuth `1.1141268448802593`, slant `2.1589114852946196e-8`. As a row in `crates/topo/src/surface_stratum_rows.rs`, whose `Patch` builds such a face:

```rust
let patch = Patch {
    kind: Kind::Cone(0.5),
    pose: Pose::turned(),
    u: (0.25, 1.25),
    v: (1e-6, 1e-3),
};
let (body, [face, _]) = patch.body::<f64>();
let (u, s) = (1.114_126_844_880_259_3, 2.158_911_485_294_619_6e-8);
// Panics in a debug build. Wanted: `Outside`, the slant under the face's.
cell_region(&body, face, (u, u), (s, s), band());
```

**Two reviews of PR 10051 met it by chance, on parts read near a cone's apex** (2026-12-23), so it is no rare cell. The cap was `fixtures::cone_cap(α, 1.0)`, turned and moved. The station that panics is the foot of a part, asked of the face's point door by the part reading:
- 59 of 780 random parts on turned cones (α 20°, 45° and 80°) panicked on that PR, and on its merge base where they were read there;
- of 20 lines half a band off the cone (four distances from the origin, five slants from 1e-7 to 1e-3), 2 panicked on that PR and 4 on the merge base, which asked more stations a part.

**It does not need PR 9896.** The same call panics with a cone's face placed at the verdict's band, which is what main does.

**A build without the assertion answered rightly wherever it was read.** With the assertion switched off, the cell above is `Outside`. So was a scan of 300 random cells at slants 1.05e-8 to 1e-6 on each of 16 faces (half-angles 0.05, 0.5, 1.3; the apex a vertex or just off the face; the apex about 0.4 and about 40 from the origin): each cell decided agreed with the closed form, at the verdict's band and at the trim's error. With the assertion on, up to 164 of the 300 panicked, more on the far faces.

**The point door panics too, asked of a point and not a cell** (review of PR 10050): 34 of 361,982 calls of `curved_face_containment`, all on a turned cone's face that runs to its apex, at points 1 to 20 nm from it, below the slants scanned above as well as in them.

**What is not shown.** The leg does run off its ruling, by its length times that tilt: about 1e-6 m over a metre at a slant of 1e-8, forty from the origin. A leg that passes that near a vertex could be read against the wrong edge. No such face was built.

**What would mend it.** The chart's own generator at `uv.x`, `radial(u)·sin α + axis·cos α` turned to the nappe, is a unit with no cancellation, and lies in the plane `SurfaceCurve::line` names, which is built from the same `u`. Near relatives, on edges and not on a door's legs: `a-cone-ruling-anchored-near-its-apex-reads-its-azimuth-off-a-short-radial-part`, `a-narrow-cones-ruling-direction-datum-widens-its-interval-near-the-apex`.
