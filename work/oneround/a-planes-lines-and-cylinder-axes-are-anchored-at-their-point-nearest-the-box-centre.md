---
id: a-planes-lines-and-cylinder-axes-are-anchored-at-their-point-nearest-the-box-centre
kind: unit
title: an import and the editor's split hold a plane, a line and an axis where their construction puts them
status: open
opened: 2026-12-19
priority: P3
cost: M
design: true
refs: [a-cone-is-stored-in-steps-form-with-its-apex-derived, plane-distance-reads-a-face-at-its-carrier-origin-a-contingent-point, an-edge-on-a-slanted-cut-is-read-off-its-plane-by-the-width-of-the-planes-stored-point]
---

**The rule** is `crates/geom-core/README.md`, "Where a carrier is held". The kernel's own constructions keep it already for planes, lines and cylinders (an extruded wall is held at the middle of its segment, a revolved one at the foot of its vertex, a section line at the point that its caller hands it). Two doors do not:

- **Import** (`crates/step-import/src/build.rs`). `at_its_stored_point` moves a line whose point the session box does not hold to its point nearest the world's origin, of those the box holds. A plane's origin and an axis point need the same: one rule for every carrier, computed correctly rounded, since at 1,000 km a plain `f64` slide moves a plane by 9.7e-11 m and a rounded one by 8.4e-14 m. A point that the box holds is kept, so a second import changes nothing. The two counts to report: a file with a far plane and one with a far axis, each refused today and built after.
- **The editor's split** (`crates/editor-core/src/verbs/split.rs`). Its plane is `PoseValue::Plane { normal, offset }`, which states no point, and the lowering takes the plane's point nearest the world's origin. It should take one beside the body it cuts. Which point of the body is the unit's to choose; a vertex's foot can leave the box, so it is asked. Today's defect: at the least ε, a brick at (980..990, 980..990) split by a 30° plane refuses, and the same plane held at (985, 985) builds.

Neither is seen at the default ε, where a stored point is refused past 731 km only, so it is P3.

**What does not change.** A sketch's plane and the caps on it stay at the sketch's origin, which its author stated. Topo's tier-3 slab rows state planes 5 km out by hand and refuse at the least ε, rightly: their comments should say so. A body trimmed far from its carrier's point and then moved can put that point outside the box, and refuses under about 6.1e-12: a limit of the kernel.

**The filed state is withdrawn.** The row asked for every plane, line and axis to be held at the point nearest the box's centre, chosen by the constructor. A move would then change every parameter on them, against "A stored direction". It would not make equal carriers store equal bits either (they agree in 3 to 4 of 10 draws). The id is the old title's.

## The import's half is done (2026-12-26)

An import stores a plane, a cylinder's axis and a line by one rule, `crates/geom-core/src/stored_point.rs`. A cylinder whose two end planes are stated 1,000 km off, and one whose axis point is, each refused at the default ε and import now. Topo's slab rows 5 km out say why their refusal at the least ε is right.

## The split is open, and is a question (2026-12-27)

**The rule** is the README's: a carrier is held at "the point that the author stated, where there is one", and otherwise "one beside the piece that the carrier is made for". A split's plane is held at its point nearest the world's origin, so the README's *Not yet* line stays.

**What was tried, and what each cost.** Four points were built and none landed.

| The plane is held at | What it cost |
|---|---|
| the foot of the body's first vertex (PR 11736, taken out there) | a cut face's `PlaneDistance` answer followed the corner that the sketch starts at |
| a point on one of nine lines of the session box, where the origin's foot is outside it (PR 11787, closed at `cdee0c71e6c`) | it is a point of the world and not beside the piece, against the rule. It jumps by up to 1,414 m as the cut is dragged or turned a little, and a selection's answer with it. Half of the brick at 980 to 990 m, moved by 3 m, refuses at the least ε |
| the point nearest the middle of the body's extent (`oneround/a-splits-plane-in-the-box-wip`) | certificates that main gets on a 10 m block, below |
| the point nearest the mean of the body's vertices (the same branch) | the same, on both corner bodies at ±1e-3 |

The middle has to be a value of the run. Read at `f64` and put back as a constant it is against DL5.2, since the body holds the point: a face asked over a range where it stands would be answered for the middle of the range alone.

**The certificates lost.** A 10 m block, cut near its middle and run over the range of one toleranced size, at ε 1e-9 with one leaf allowed. "Skew" is the normal (0.48, 0.6, 0.64):

| Toleranced | The cut | At the origin's foot (main) | At the middle of the extent |
|---|---|---|---|
| one corner's x, where another corner ties with it for the block's side, ±1e-6 and ±1e-3 | skew | certifies | refused |
| the same corner standing 1 m out alone, ±1e-3 | skew | certifies | refused |
| the whole side, or the height, ±1e-3 | skew | certifies | certifies |
| the tied corner, up to ±0.1 | upright at 30°, or square | certifies | certifies |

The refused reading is `CertifyRead::OnSurface2` (`an-edge-on-a-slanted-cut-is-read-off-its-plane-by-the-width-of-the-planes-stored-point`). A skew cut that does certify took 41 s to 410 s, by how the point is written, against 14 s (unoptimised).

**The question.** The author usually states a point of a split's plane, since the pose is built through one, and the pose drops it: `PoseValue::plane_through` (`crates/editor-core/src/pose.rs`) keeps the normal and the offset. Should a plane's pose keep the point that it was stated through? `PoseValue::Plane` says that it holds what is known of a plane up to motion in it, and that no reader sees a point in it. So it has to be said what two poses of one plane at different points are to whoever compares them: the readers of `PoseValue::Plane` in `pose.rs`, `mate/value.rs` and `names/geompred.rs`. What such a point costs over a range is not measured.
