# Probes of the review of PR 11065 (never merged)

A crate of its own: copy it outside the checkout, rename `Cargo.toml.txt`, and copy the repo's
`Cargo.lock` and `rust-toolchain.toml` beside it. Its paths name `/home/user/cad`.

- `tests/spline_split.rs`: a split spline edge joins back at `f64` and refuses over a box.
- `src/bin/p1.rs`: `StatedCurve::param_of` across a half turn, on every closed analytic kind.
- `src/bin/p2.rs`: the carry's rule across a thin ellipse's tip (the rule is copied).
- `tests/turn_on.rs`: the exact-zero rule on a periodic loop named a turn on; four Booleans over a box.
- `src/bin/p4.rs`: random cuts and Booleans; needs `instrument.patch` and `REV_PROBE=1`, read by `an.py`.

The re-run at dfc03fbad0 (the files as they stand now; the first run's are in the history):

- `tests/needle.rs`: a needle ellipse cut from a cylinder refuses `NotTransverse` before any join.
- `src/bin/p3.rs`: a loop that the speed at one end does not see.
- `mutants-at-dfc03fbad0.patch`: `MUT=zero` and `MUT=one_end` in `carried_far`, run on topo's `carry` rows.
