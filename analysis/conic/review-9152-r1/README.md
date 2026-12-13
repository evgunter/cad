# Review probes, PR 9152 at d8d7dc3e4e (lane r1)

Scratch probes a reviewer ran; none is wired into a suite here.

- `probe.rs`, `cone_probe.rs`: mounted in `crates/geom-brep/tests/all.rs`
  by `#[path]` on the head; print-only.
- `base_probe.rs` (+ `cone_probe.rs`): the same ladders on the base
  (`origin/conic/polynomial`, a3f6d07a0d).
- `oracle.py`, `cone_oracle.py`: 60-digit (mpmath) readings of the
  `ORACLE` / `CONEDATA` lines the probes print.

Rows worth keeping as suite rows (through the fix pass):
- `c3_centre_held_generic` and `p8_centre_held_envelope`: a centre-held
  conic's plane image on its own plane, by size, at both ε.
- `c2_cone_off_ladder`: the cone bound refuses a cone 30 ε off at every size.
- `p3_degree_two_in_along`, `p4_mixed_along_free`, `p7_along_on_line_carrier`:
  hand-built rows the certifier meets.

## Delta read at 53e9aa2c58

`probe.rs` gains `d1_arc_held_slice` (table 3's arc-held rows) and
`d2_far_origin_plane` (the frame-rounding charge, with `ORACLE` lines for
`oracle.py`). Mutants of `plane_along_envelope` run by hand, not kept:
mid-span only (killed by `each_term_of_the_plane_envelope_holds_its_own_miss`),
the frame charge dropped (survives), the normal component of the miss
dropped (survives).
