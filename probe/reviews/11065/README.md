# Probes of the review of PR 11065 (never merged)

A crate of its own: copy it outside the checkout, rename `Cargo.toml.txt`, and copy the repo's
`Cargo.lock` and `rust-toolchain.toml` beside it. Its paths name `/home/user/cad`.

- `tests/spline_split.rs`: a split spline edge joins back at `f64` and refuses over a box.
- `src/bin/p1.rs`: `StatedCurve::param_of` across a half turn, on every closed analytic kind.
- `src/bin/p2.rs`: the carry's rule across a thin ellipse's tip (the rule is copied).
- `tests/turn_on.rs`: the exact-zero rule on a periodic loop named a turn on; four Booleans over a box.
- `src/bin/p4.rs`: random cuts and Booleans; needs `instrument.patch` and `REV_PROBE=1`, read by `an.py`.
