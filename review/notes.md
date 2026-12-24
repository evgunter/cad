# Review notes, f5d63dee5c (HELD; re-check all on the new head). Nothing run yet; all by reading.
- Mutant switch patch: mutants-on-f5d63dee.patch (CAD_MUT env / thread-local; 1 = stage off). review_m2_rows.rs not yet written.
- Probe plan: planted contacts (inside/end/seam/wrap/tiny/closed, tilts, high eccentricity, far line origins), stage on vs off, both orders, f64 + Interval, eps 1e-6/1e-9/1e-12; doubtful ones to mpmath.
- Lead: near the one-curve zero edge, f64 may say shared while Interval escalates in decides_one_curve, then the stage says shared: None (both decide, differ). Before, Interval refused. pairing_gap is bit-symmetric, so order should be fine.
- Lead: geom-core README says no site holds a rounding bound. far-centre marker is about conics; the charge also covers a line's parameters.
- Lead: consumers reading shared.is_none() after an undecided one-curve reading (section_loops.rs:475, census.rs:6892, reduce.rs:2546).
- Check NaN direction (zero chord, end on other span), log identity when the stage does not answer.
