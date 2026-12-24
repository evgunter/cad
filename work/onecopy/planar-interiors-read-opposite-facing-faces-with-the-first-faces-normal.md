---
id: planar-interiors-read-opposite-facing-faces-with-the-first-faces-normal
kind: issue
title: planar_interiors_meet reads two faces facing opposite ways as sharing interior where they only abut
status: open
opened: 2026-12-24
priority: P3
cost: E
---


**Found by running it**, in the unit
`census-pass-5-reads-two-lines-through-its-own-reader-beside-the-tables-line-line-arm`;
the change there neither causes nor touches it.

`planar_interiors_meet` (`crates/topo/src/census.rs`) reads each face's
corners against the other, and hands `cones_meet` one `axis` for both
orders: the first face's outward normal. `cones_meet` asks for the normal
of the face it is handed first. In the second order that is the other
face, so under `Facing::Opposite` both cones are read about the wrong
normal, each as its complement, and two complements share a sector.

**Measured** at `f64`: the top of a block `[-1, 1] × [-1, 0]` and the
bottom of a block `[0.5, 1.5] × [0, 0.3]`, both at `z = 0`, share an edge's
length and no interior. `Facing::Opposite` reads `Ok(true)`, from the
second block's corner `(0.5, 0, 0)` on the first's edge.

**What it costs today.** The one caller that passes `Opposite` to planar
faces is `one_record_overlap`, which on `Ok(true)` keeps the region
door's refusal. So a pair that could be certified apart stays refused, and
nothing passes that should not: a user sees a refusal that is not owed. `face_interiors_meet`'s other callers pass
`Facing::Same`, where the two normals agree.

**Done when** the axis is the normal of the face read first, in either
order, and a row reads two opposite faces that only abut as `Ok(false)`.
