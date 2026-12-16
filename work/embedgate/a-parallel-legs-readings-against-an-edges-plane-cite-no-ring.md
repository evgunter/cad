---
id: a-parallel-legs-readings-against-an-edges-plane-cite-no-ring
kind: issue
title: A ring torus's parallel leg reads its radius R − r again against an edge's plane, and in its own frame
status: open
opened: 2026-12-15
priority: P3
cost: M
---

## Finding

`bool3_torus_doors::a_boolean_on_a_torus_decides_no_ring`
(`crates/sweep/tests/bool3_torus_doors.rs`, its `READINGS`) pins three
readings of a turned donut's ring half `R − r`, bit for bit, by a leg of
the torus region's walk. The leg is the inner equator's parallel, radius
`R − r`, from a station at `v = π`. They were traced to their edges in
the run "a brick through the donut's tube":

- `on_surface_circle_frame` (127 at the boolean, 2 at tier 3): the leg's
  own mint, `SurfaceCurve::parallel` → `circle` →
  `from_axis_and_reference`
  (`crates/geom-brep/src/curve_pair/on_surface.rs:482-502`). It decides
  the seam's length `|start − center|`, which is `ρ`. The parallel's
  radius two lines above is taken "positive by the ring's own decision"
  on a ring torus, and the frame decides it anyway.
- `curve_face_pose_belly_graze` (113, 0): the leg's reach `ρ − |d₀|` past
  a profile meridian's plane (`EdgeKey(1v1)`, `EdgeKey(2v1)`), at
  `crates/geom-brep/src/curve_face/pose.rs:1032`. The plane holds the
  axis, so `d₀` rounds away and the margin is `ρ`.
- `curve_face_pose_plane_parallel` (15, 0): the leg's swing
  `ρ·|sin θ|` across the brick side's spiric plane (`EdgeKey(13v1)`,
  `EdgeKey(18v1)`), at `pose.rs:1124`. The plane is parallel to the
  axis, so the margin is `ρ`.

Where a leg's plane relation makes the margin `ρ` itself, each asks
again whether `ρ > 0`, which the held `geom::RingTorus` decided at its
mint. In band, the two pose readings set one path aside as a graze and
the walk reads another. The frame refuses the leg.

## Asked

A ring-cited form for each, so that no predicate is asked there:

1. The circle frame of a ring torus's parallel cites the ring for its
   seam's length, as the radius does (`on_surface.rs`, `parallel`). This
   is the cheap one, and it removes `on_surface_circle_frame`'s hits on
   both runs, the boolean's and tier 3's.
2. A ring torus's parallel against an edge the region holds to be this
   torus's meridian lands in closed form at chart `(u_edge, v_leg)`. The
   edge's family is read by the chart's iso reading
   (`geom_brep::chart_iso_family`), which decides its own class gates,
   not `ρ`. No pose is asked.
3. The swing across a plane parallel to the axis. No record yet says a
   plane is parallel to the axis, so this one has no form until such a
   record exists.

Each lands with `READINGS` re-pinned to its lower count.
