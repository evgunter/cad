# The departure against a cone and a spline

`sweep.rs` puts a corner of a block, or of a half disc's prism, on a wall of
a frustum or of one of three lofts, and runs the six Booleans of each pose.
The volumes come from the partner's own lines followed through the host's
equation, and read no kernel code. It covers seven directions along the
wall, nine tilts off it (0 to ±0.2, down to ±1e-7) and six rolls, at a rim, a
seam, a corner and inside the wall.

Copy it to `crates/sweep/examples/dek_sweep.rs` in each tree, build it with
`cargo build --release -p sweep --example dek_sweep`, and run it with
`CAD_TOLERANCE_EPS` set. `ONLY` keeps the poses whose name holds it, `STEP`
takes one pose in so many, and `THREADS` says how many run at once. Sort the
two outputs and hand them to `compare.py`, which prints the operations that
are wrong and those that changed.
