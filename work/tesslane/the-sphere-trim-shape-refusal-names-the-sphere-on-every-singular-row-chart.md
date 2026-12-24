---
id: the-sphere-trim-shape-refusal-names-the-sphere-on-every-singular-row-chart
kind: issue
title: TessellateError::SphereTrimShape names the sphere but is raised on a cone or spindle sheet face too
status: open
opened: 2026-11-14
priority: P3
cost: E
---


Found by `one-chart-table-and-the-lane-takes-every-analytic-chart` (branch `tesslane/chart-table`).

`mesh::trimmed::singular_row_shape` states the sphere arm's pole-side refusals once for every chart row with a singular row (`mesh::chart_table`): a sphere's poles, a cone's apex, a spindle sheet's apexes. It raises `TessellateError::SphereTrimShape { cause: PastPole | SeamTwice | BothNappes | SingularUndecided }` (a loop round a singular point inside the face, once `PoleInside`, now refuses `DomainUnread` at the ring door), and `chords::FaceLattice::speeds` raises `SphereTrimShape { cause: ThroughPole }` for an image through a singular row on any of those charts. The variant's name and `SphereTrimCause`'s say sphere and pole; on a cone face the row is the apex.

The variant is public: `crates/pncad-py/src/py/mesh.rs` and `crates/pncad-py/src/tags.rs` (`"sphere_trim_shape"`) project it, `scripts/payload-rung-sweep.py` names `SphereTrimCause`, and `crates/mesh/tests/errors.rs`, `crates/sweep/tests/tilted_sphere_pair.rs` and `crates/sweep/tests/spheres_crossing_off_every_edge.rs` match it. A rename to a chart-neutral name (and `ChordBudget` staying the sphere's) is a public-surface change with a binding tag, not done in the unit that widened what the variant covers; the variant's docs say what it covers now.

## `SeamTwice` is gone (LATHE, 2026-11-23)

`SphereTrimCause::SeamTwice` no longer exists (branch
`lathe/seam-twice-remnant`): off a singular point, a vertex at two chart
locations is one vertex on the chart's cut met from both sides, which
every analytic arm now meshes, and `trimmed::repeat_columns` keeps
#678's one-column shape off it. The causes this row would rename are
`PastPole | BothNappes | SingularUndecided`, plus `ThroughPole`,
`ChordBudget` and `DevelopedMerge`.

## `ChordBudget` is gone (TESSLANE, 2026-12-05, branch `tesslane/near-pole-circle`)

`SphereTrimCause::ChordBudget` no longer exists: the chord schedule is graded along the edge (`mesh`'s `chords::Schedule`, `schedule.rs`), so a circle near a pole asks a few hundred chords where the uniform schedule asked 10⁴ to 10⁶, and the sphere arm's per-edge budget (`trimmed::MAX_SPHERE_EDGE_CHORDS`) retired with it. The causes this row would rename are `PastPole | ThroughPole | BothNappes | DevelopedMerge | SingularUndecided`. Its readers outside `mesh` were the Python binding's note (`SphereTrimCause::name`, `"chord_budget"`), which no stub or test names, and this row.

## Merged from `a-spline-collapsed-sides-undecided-vertex-refuses-under-a-variant-named-for-a-sphere` (2026-12-24)

A fourth case the name does not cover: a vertex on a spline chart's collapsed side that the band cannot place (`CollapsedSides::holds`, `crates/mesh/src/trimmed.rs`) refuses `SphereTrimShape { cause: SingularUndecided }`. Neither the variant's doc nor the cause's names a collapsed side. The new name should say what it covers: a trimmed face's shape about a chart's singular set (poles, apexes, collapsed sides). The cause words (`"singular_undecided"`) need not move; the binding tag `"sphere_trim_shape"` moves with the variant.
