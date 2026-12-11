# Conic distance walk: base-against-head battery

`cdw_battery.rs` is a `geom-brep` example (copy it to
`crates/geom-brep/examples/` and run
`cargo run --release -p geom-brep --example cdw_battery`). It builds 960
bodies (tori, spheres, walls; circles and ellipses winding, along the
tube, Villarceau-like, at stand-offs ±1e-7, ±1e-6, ±1e-5 m) and reads
each through `curve_face::cross` on the arc (−3, 3) at ε 1e-8, 1e-9 and
1e-12 (K = 10).

Columns: ε, label, verdict (`ok:<pose>:<meetings>` or
`refused:<found>:<first window's why>`), wall time in µs (release).

- `base-7e37b47ce.tsv`: origin/main at 7e37b47ce.
- `head-c6b34123e.tsv`: oneround/conic-distance-walk-wip at c6b34123e.

Label: `<near|far> <surface> <carrier><variant> <stand-off>`; tori are
`t1` (R 1, r 0.25), `t4` (4, 1), `thin` (100, 0.01), `t20` (80, 20),
`t300` (600, 300), `fat` (1, 0.9), `closed100` (100, 99.9),
`closed300` (300, 299.99), `thin300` (400, 0.5); `far` moves the
surface to (−150, 80, 40). `wind<k>`: a circle about a point 1e-3·r off
the core in a meridian plane, normal tilted 0, 1e-3, 0.2, radius
r + 1e-3·r + s. `villarceau`: centre (0, r, 0), normal tilted asin(r/R)
from the axis, radius R + s.
