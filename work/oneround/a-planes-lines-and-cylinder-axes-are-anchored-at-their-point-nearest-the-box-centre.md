---
id: a-planes-lines-and-cylinder-axes-are-anchored-at-their-point-nearest-the-box-centre
kind: unit
title: an import and the editor's split hold a plane, a line and an axis where their construction puts them
status: closed
opened: 2026-12-19
priority: P3
cost: M
refs: [a-cone-is-stored-in-steps-form-with-its-apex-derived]
closed: 2026-12-26
---

**The rule** is `crates/geom-core/README.md`, "Where a carrier is held". The kernel's own constructions keep it already for planes, lines and cylinders (an extruded wall is held at the middle of its segment, a revolved one at the foot of its vertex, a section line at the point that its caller hands it). Two doors do not:

- **Import** (`crates/step-import/src/build.rs`). `brought_into_the_box` moves a line whose point the session box does not hold to its point nearest the world's origin, of those the box holds. A plane's origin and an axis point need the same: one rule for every carrier, computed correctly rounded, since at 1,000 km a plain `f64` slide moves a plane by 9.7e-11 m and a rounded one by 8.4e-14 m. A point that the box holds is kept, so a second import changes nothing. The two counts to report: a file with a far plane and one with a far axis, each refused today and built after.
- **The editor's split** (`crates/editor-core/src/verbs/split.rs`). Its plane is `PoseValue::Plane { normal, offset }`, which states no point, and the lowering takes the plane's point nearest the world's origin. It should take one beside the body it cuts. Which point of the body is the unit's to choose; a vertex's foot can leave the box, so it is asked. Today's defect: at the least ε, a brick at (980..990, 980..990) split by a 30° plane refuses, and the same plane held at (985, 985) builds.

Neither is seen at the default ε, where a stored point is refused past 731 km only, so it is P3.

**What does not change.** A sketch's plane and the caps on it stay at the sketch's origin, which its author stated. Topo's tier-3 slab rows state planes 5 km out by hand and refuse at the least ε, rightly: their comments should say so. A body trimmed far from its carrier's point and then moved can put that point outside the box, and refuses under about 6.1e-12: a limit of the kernel.

**The filed state is withdrawn.** The row asked for every plane, line and axis to be held at the point nearest the box's centre, chosen by the constructor. A move would then change every parameter on them, against "A stored direction". It would not make equal carriers store equal bits either (they agree in 3 to 4 of 10 draws). The id is the old title's.

## Resolution

One rule for every carrier, `crates/geom-core/src/stored_point.rs`, and no point of it follows a body.

- **Import**: a cylinder whose two end planes are stated 1,000 km off, and one whose axis point is, each refused at the default ε and import now. Topo's slab rows 5 km out say why their refusal at the least ε is right.
- **The editor's split** keeps its plane's point nearest the origin where the box holds it, so nothing moves at everyday sizes. Where the box does not, the plane is stored where it meets one of the box's own lines. The brick at 980 to 990 m splits at the least ε.

The split's point is not beside the body, as the second point above asks. A point read off a vertex of the body was built and taken back (PR 11736): a `PlaneDistance` selection reads a cut face's stored point, so one cut answered "on" or "inside" by the corner that its sketch starts at. That the selection reads such a point at all is `work/refs/plane-distance-reads-a-face-at-its-carrier-origin-a-contingent-point.md`.
