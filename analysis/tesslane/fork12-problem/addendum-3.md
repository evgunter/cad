# Addendum 3 (2026-12-14T20:43Z): the implementer's measurement M-b, columns read from the rim's chord points

Asked: with the lattice's columns on a torus face replaced by the u of each rim chord point (an uncommitted hack), what do the refusing cells do, with the signed removal on and off, at five δ? Its reply, verbatim (the orchestrator has checked none of it):

(lattice-node-out) M-b: one division, hacked (uncommitted). Measured.

The hack: on a torus face, the lattice's columns are the u of every trim-polygon point with v == v0 or v1, strictly inside (u0, u1), deduplicated at 1e-9. Rows are unchanged. `nu` for the metric is cols + 1. Node steps are the smallest column gap and the row's own gap.

Cells: r 0.1 at c 0.54, 0.55, 0.56, 0.58, 0.8, 0.85, 0.95; r 0.05 at c 0.58, 0.85; plus r 0.02 c 0.95 (M-a's odd cell). δ 1e9, 1, 0.3, 0.2, 0.1. Each with the signed removal ON and OFF.

RESULT: all 100 runs (10 cells × 5 δ × on/off) mesh and pass check_mesh.
- No face of any cell takes a single fold round, removal round or correction round, with removal on or off. The probe logged no face with a nonzero round count.
- ON and OFF give identical triangle counts cell by cell. For example: r 0.1 c 0.56 has 104 / 104 / 104 / 120 / 168 triangles at δ 1e9 / 1 / 0.3 / 0.2 / 0.1; r 0.1 c 0.95 has 172 … 236; r 0.05 c 0.85 has 120 … 184.
- Main refuses at δ 0.3 (r 0.1 c 0.8/0.85/0.56). The cells the signed rule leaves refused (c 0.54–0.58, r 0.05) mesh here, with no round.

Inferred, not measured: with the columns on the rim points, every rim chord's third corner in the lattice can sit at a chord end's azimuth rather than near its middle, so no rim triangle folds. M-d (one division over the ci set and the pole map) says whether the removal is ever reached with it in. Running M-c (wide) and M-d next.
