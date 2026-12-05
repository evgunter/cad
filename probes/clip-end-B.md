# design-clip-end-B probes (measurement only; not for merge)

Env-guarded probes on main 6b41c4293:
- CLIPEND_PROBE: clearance::boundary_of prints each row's eval ends, the
  lift's joint/exit points, the deck and the pcurve; injective's reach
  loop prints each `meets` read.
- CLIPEND_RATE_EXACT: geom_brep::angle_rate returns T::count(winding)
  (the winding read as the exact integer slope it is) instead of tau/tau.
- CLIPEND_LOCAL / CLIPEND_SIDES: where present_chart_in returns Local.
- clipend_probe_crossing_rods_mirrored: the two mirrored rods' verdicts.
- CLIPEND_DISJOINT: extent_of's corners whose two ends do not overlap.

Measured (Interval): the wall 1v11's rows are Harmonic, not Iso*, so
Lift::corner/joint_point read no corner on it (joint == eval on every
row). The arc 4v3's end at 2pi is [6.283185307179583, 6.283185307179592]
in all five poses; with CLIPEND_RATE_EXACT it is the span's end
[6.283185307179586, 6.283185307179587] and the wedge holds in all five
poses at both scalars. The injectivity suite with CLIPEND_RATE_EXACT:
145/147, red a_nodes_corners_hold (union mirrored, Interval, 1 refused)
and a_two_arc_lunes_hollow_holds... (split at 0 mirrored, Interval,
Departure across 6v1); both green on main.
The mirrored crossing rods' Local is stamped at curved_walls ->
beside_line (1447 of 1447), never at the reach.
