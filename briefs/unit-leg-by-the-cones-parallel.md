# Unit: a cone's parallel leg, and a sphere's small circle, read an edge that stands off its surface on the wrong side (P0)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`), whole. **Branch:** `embed/leg-by-the-cones-parallel`, from `origin/embed/leg-by-the-crest` (538dcebbc8 or later). You are its only writer, and push nowhere else.

**The defect, live on main and shown at the door.** To tell on which side of a face's boundary a point lies, the kernel walks a *leg* along the surface and crosses the edges. On a cone the leg along a parallel crosses an edge where the edge meets the parallel's plane. Where the edge stands `m` off the cone, and up to eps is allowed, that is `m·tan a` along the slope from where the edge's foot meets the parallel (`a` the half-angle). `RuledFaceRegion::contains`, f64, a strip between two tilted plane sections, the face moved 0.9e-9 along its normal, right / wrong / undecided:

| half-angle, edges | band (0.5e-9, 1e-9) | band (1e-9, 1e-8) |
|---|---|---|
| 80°, ellipses | 238 / 50 / 0 | 288 / 0 / 0 |
| 89°, ellipses | 176 / 112 / 0 | 238 / 50 / 0 |
| 89°, splines | 269 / 11 / 8 | 273 / 5 / 10 |
| 45° | none wrong | none wrong |

A wrong point lies up to 5e-8 m from the edge, five times the band's top. On a sphere the leg along a small circle has the same gap by `m·cot ψ` (`ψ` its angular radius): wrong on aimed paths at ψ = 0.02 and 0.1. No wrong answer of the door is known there, since it takes an exact great circle first.

**The row**: `work/embed/a-cones-parallel-and-a-spheres-small-circle-read-an-edge-off-its-surface-without-its-stand.md`. Give it P0, `cost: M`, and the table.

**The mend, unless you find better: the torus's, `SurfaceCurve::square`** (`crates/geom-brep/src/curve_pair/on_surface.rs`, on your base). Cross the edge with the surface that the face's normals along the leg make up: on a cone the cone square to it, with its apex on the axis; on a sphere the cone from its centre through the circle. An edge meets that surface exactly where its foot meets the leg, however far off it stands. So it is one rule for every surface of revolution, and it should read as one in the code: `square` with one arm for each surface, the direction table's words made general, no second copy.

**Look first at:**
1. **What the crossing reading can do with a circle, an ellipse and a spline against a cone**: whether it answers, its windows, its cost, at half-angles from 5° to 89.9° and by the cone's apex, against the plane. A path set aside where main answers is a body refused: count it.
2. **Where the plane is square enough.** On a slender cone the shift is far under the band, and the plane is cheap and exact. If you keep it there, the switch is decided by a bound with a margin, `m·tan a` against the band's bottom, and never by a list of angles. `m` itself is known for an edge with a certificate; say which bound of it you use. One reading everywhere is the simpler final state: prefer it if cost and answers allow.
3. **The apex and the pole**, where the parallel shrinks to a point, and a flat cone whose square cone closes on the axis.
4. **The leg's own section** (`Section`): the square cone cuts the face's cone in one parallel on each nappe, and a sphere in one circle on each. Which one is the leg's has to be told, as `Section::Square` does.
5. **Every other reader of a leg's plane**: `across`, `plane_surface`, the side's sign in `region.rs` and `ruled_region.rs`, `sphere_region.rs`'s aimed path. A sign read from the plane after the crossing was read from the cone is the same defect again.
6. **Every other place that reads an edge by a plane for a surface it stands off**: search by shape. File what you find.

**The first commit** is the witness: the lane of the leg by the crest has the fixture (session `session_018u3gVJetyTxH3CMHQHnFFP`; ask it to push it to a scratch branch, and do not wait for it: the table's words are enough to build one). Red on main's reading, then green.

**Bars.** No wrong side at either band, at 1e-6, 1e-9 and 1e-12, at `f64` and `Interval`, over half-angles 5° to 89.9° and ψ from 0.005 to a right angle, with circles, ellipses and splines, the face moved both ways. No station that main places right is left undecided, or each is named with its reason. The doors over the bodies that the kernel builds: no verdict moves but from wrong to right. Cost of the cone's and the sphere's region doors within a tenth of main's, or say what it buys.

**Meanwhile** the base moves: PR 10052's fix pass and the crest unit both merge main into it. Merge `embed/leg-by-the-crest` when its lane tells you its head.

**Checks**: by the common rules, `geom-brep`, `topo` and `sweep`, `sweep`'s slow set, the endpoint census if it counts a file of yours.

**Review tier: dual, letter M**, set here before any draw: a silent wrong side in a door that every placement on a cone asks, on the argument that the crest unit has already made.

**Report** as `CONE PARALLEL READY <head>`: the counts before and after in one table, the argument in ten lines, the cost, what moved, what is filed, and a PR body's draft (what was wrong, what is read now, what moves). An early note, `CONE PARALLEL PLAN`, once you have looked at 1 and 2 and before you write the kernel edit.
