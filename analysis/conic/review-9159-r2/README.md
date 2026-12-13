Reviewer probes for PR 9159 at 4f1cd433 (lane r2). Not suite rows.

- bits.rs: base-vs-head bit dump (circles, centre-held, vertex-anchored); build as a geom example with SEMI_DIAM -> semi_diameters (head) / semi_axis_vectors (base).
- eval.rs + eval_oracle.py: arc-held evaluator, running point and read-back against a 50-digit oracle of the stored numbers. JETS=1 adds Position height/squared_distance jets; jets_oracle.py checks their bounds.
- cyl.rs + cyl_oracle.py: plane_cylinder_section's anchor residual on wall and plane, f64 and Interval.
- resol.rs: carrier_resolution::resolution on real tilted cylinder sections, part moved off the origin, both in-box branches; resol2-{base,head}.txt.
- sweep_builds_probe.rs: appended to crates/sweep/tests/section_end_poses.rs, perturbs the BUILDS rows; logs alongside.
