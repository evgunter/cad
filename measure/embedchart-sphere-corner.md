# EMBEDCHART sphere-corner: trace (lane `embedchart/sphere-corner`)

MEASUREMENT ONLY, never merges. Dev profile at `CARGO_PROFILE_DEV_OPT_LEVEL=1`,
`--exact --nocapture`, one test per process. Trace: `TMP_SC_TRACE=1`.

## On main `2b5af53c6` (commit `MEASUREMENT ONLY: departure's both-stuck return traces ...`)

`a_lunes_hollow_with_its_seam_off_the_equator_refuses_across_the_seam`
(passes: refuses `Departure` across the seam), 2 both-stuck returns:

    TMP_SC both-stuck near_e=1 near_v=2 | X Sphere u=(-0,6.283185) v=(-1.570796,1.570796) w=6.28e0 Structural [e0:unread e1:unread e2:iso/S] verts=3 | Y Sphere (same) Structural [e0:unread e1:unread e2:iso/S] verts=3

The root cell (the whole window, width 2π), each sphere half against the
other across the seam `e2` (an `iso` line of the stored chart, the
parallel at the seam's latitude), both its ends near. Each half's other
two edges are the cavity caps' circles, `unread` (no chart image: the
stored row is `Pcurve::Projected`). Stored chart: `beside_curve`'s unread
corner at each seam end (`corner_of` gives `{read: seam, other: cap}`,
`reading` gives `None`: the sphere arm needs `u.curve`, which a projected
row lacks) → `Structural`. Pose: `poses_of` keeps no pose (the shared seam
is a line of none), and its `unread_corner` does not fire with two
touched vertices → `None`, the stored `Structural` kept. Both stuck → the
refusal, with no split. No separator is offered.

## On `embedchart/sphere-corner` (merged here)

`fix-trace.txt`: every sphere × sphere pair certified with a corner
presentation, per ask of `a_lunes_hollow_holds_across_its_seam_in_five_poses`.
At 0.4 as built, f64: 10 such pairs, all at cell width π/4, each half
presented on the stored chart (axis `y`) by the seam's side (`YLo` above the
parallel 0.4, `YHi` below), its rectangle widened to the corner's vertex;
separator the seam's own plane (normal `y`), `Positive` on the upper half,
`Negative` on the lower, band 1e-9. Every certified corner pair in every
ask is parted by the seam's plane.
