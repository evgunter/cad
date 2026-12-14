# The cone section's focal image, by size and by distance from the origin

Scratch measurements for `conic/chart-focal`. Nothing here is wired into a suite.

- `focal_ladder_probe.rs`: the probe, mounted in `crates/geom-brep/tests/all.rs` by `#[path]` while it ran. It builds `plane_cone_section`'s near-parabolic sections of the cone of half-angle 0.5, with the plane tilted `δ = 1e-1 … 1e-10` off the opposite generator. The whole fixture sits at the origin or is moved `(1, 0.7, −0.3)·far` for `far = 1e3, 1e6, 1e9`. For each it runs `chart_pcurve` then `PcurveCache::certify` on the cone over `±0.5/b` about the anchor, and prints the verdict, the image's fields (`IMAGE`) and the carrier's stored data (`CONEDATA`).
- `cone_oracle.py`: in 60 digits, the stored arc's distance from its cone over the span.
- `image_oracle.py`: in 60 digits, the stored image's distance from the stored arc over the span. The slant is read exactly from the carrier's height, so the number is the azimuth's own miss (`u0`, `t0`, `β`, `sense` as stored).
- Both oracles read each double through `float()` of Rust's shortest round-trip print, which is the exact double, and then into `mpf`. No decimal is ever parsed as a decimal.
- `table.txt`: per ε, size and offset, the oracle numbers, the base verdict (`conic/chart-image` at 27a3f31dff) and the head verdict with its envelope.
- `probe_output_head_*.txt`, `probe_verdicts_base_*.txt`: the raw lines.

Run: `python3 image_oracle.py probe_output_head_1e-12.txt`, and the same for `cone_oracle.py`.
