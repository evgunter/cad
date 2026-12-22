---
id: a-double-double-sin-cos-and-dot
kind: issue
title: Dd has no sin/cos or three-vector dot, so five test oracles keep a private Taylor sin_cos and six a private [Dd; 3] dot
status: open
opened: 2026-12-17
priority: P4
cost: M
---


## What

`geom_core::exact::Dd` (PR 9494) has `+ − × ÷` and `sqrt`. It has no
sine or cosine and no three-vector dot. Each oracle that needs one keeps
a private copy over `Dd`.

Private Taylor `sin_cos`, five copies:

- `crates/geom-brep/src/curve_face/conic_oracle/cone_cut.rs` `sin_cos`
- `crates/sweep/examples/conic_past_band_probe.rs` `sin_cos`
- `crates/geom/src/cover/tests/held_arc_sweep.rs` `sin_cos`
- `crates/geom/src/cover/tests.rs` `stored_arc`'s `sin`
- `crates/geom-brep/src/curve_face/conic_oracle/exact.rs` `sin_cos`, reduced by the nearest `π/8` and undone by `sixteenth` (it arrived from main in the merge of 2026-12-19)

Private `[Dd; 3]` dot, six copies:

- `crates/geom-brep/src/curve_face/conic_oracle/cone_cut.rs` `dot`
- `crates/geom-brep/src/curve_face/conic_oracle/exact.rs` `dot`
- `crates/geom-brep/src/curve_face/line_clearance_fuzz.rs` `dot`
- `crates/topo/src/boolean/planar_lane_rows.rs` `dot`
- `crates/sweep/tests/near_circular_sections.rs` `dot`
- `crates/sweep/examples/conic_past_band_probe.rs` `dot3`

The copies are not identical: their argument ranges, reductions and
term counts differ. All of them are test or probe code.

## Fix

Add one `Dd` sine/cosine to `geom_core::exact`, with its algorithm and
error bound cited the way `Dd`'s other operations cite theirs, behind
`test-support` if no production reader appears. Add one dot over
`[Dd; 3]`. Route the copies above onto both, and say per site whether
its value moved.

The priority is P4: each copy is a test oracle, and none is known to be
wrong.

Moved from SPARE to COMB on 2026-12-19 by `git mv`: filed on SPARE by PR 9494's fix pass, whose program holds no charter of its own. Id and body unchanged.
