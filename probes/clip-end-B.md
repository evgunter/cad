# design-clip-end-B probes (measurement only; not for merge)

Env-guarded probes on main 6b41c4293:
- CLIPEND_PROBE: clearance::boundary_of prints each row's eval ends, the
  lift's joint/exit points, the deck and the pcurve; injective's reach
  loop prints each `meets` read.
- CLIPEND_RATE_EXACT: geom_brep::angle_rate returns T::count(winding)
  (the winding read as the exact integer slope it is) instead of tau/tau.
- CLIPEND_LOCAL / CLIPEND_SIDES: where present_chart_in returns Local.
- clipend_probe_crossing_rods_mirrored: the two mirrored rods' verdicts.
