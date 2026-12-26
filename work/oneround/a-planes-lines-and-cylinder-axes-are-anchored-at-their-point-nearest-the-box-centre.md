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

- **Import** (`crates/step-import/src/build.rs`). `anchored_by_its_surfaces` moves a line whose point the session box does not hold to its point nearest the world's origin, of those the box holds. A plane's origin and an axis point need the same: one rule for every carrier, computed correctly rounded, since at 1,000 km a plain `f64` slide moves a plane by 9.7e-11 m and a rounded one by 8.4e-14 m. A point that the box holds is kept, so a second import changes nothing. The two counts to report: a file with a far plane and one with a far axis, each refused today and built after.
- **The editor's split** (`crates/editor-core/src/verbs/split.rs`). Its plane is `PoseValue::Plane { normal, offset }`, which states no point, and the lowering takes the plane's point nearest the world's origin. It should take one beside the body it cuts. Which point of the body is the unit's to choose; a vertex's foot can leave the box, so it is asked. Today's defect: at the least ε, a brick at (980..990, 980..990) split by a 30° plane refuses, and the same plane held at (985, 985) builds.

Neither is seen at the default ε, where a stored point is refused past 731 km only, so it is P3.

**What does not change.** A sketch's plane and the caps on it stay at the sketch's origin, which its author stated. Topo's tier-3 slab rows state planes 5 km out by hand and refuse at the least ε, rightly: their comments should say so. A body trimmed far from its carrier's point and then moved can put that point outside the box, and refuses under about 6.1e-12: a limit of the kernel.

**The filed state is withdrawn.** The row asked for every plane, line and axis to be held at the point nearest the box's centre, chosen by the constructor. A move would then change every parameter on them, against "A stored direction". It would not make equal carriers store equal bits either (they agree in 3 to 4 of 10 draws). The id is the old title's.

## Resolution

- **Import** holds a plane, a cylinder's axis and a line by one module, `crates/step-import/src/held.rs`: the file's point where the box holds it, and otherwise the carrier's point nearest the world's origin of those the box holds, computed exactly and rounded once. A cylinder whose two end planes are stated 1,000 km off, and one whose axis point is, each refused at the default ε and import now.
- **The split** holds its plane at the foot of the body's first vertex, in the body's own order, whose foot the box holds (`held_beside` in `crates/editor-core/src/verbs/split.rs`). The first and not the nearest: a cut through a body's middle has several nearest, and rounding would choose. Where no foot is held the plane stands as before.
- Topo's slab rows 5 km out say why their refusal at the least ε is right.
