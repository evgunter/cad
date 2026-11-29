---
id: torus-torus-tangent-arm-counts-a-stand-in-loop
kind: issue
title: torus_torus lists one tangent loop as Counted where two tori tangent along a meridian also cross along two curves through its poles
status: open
opened: 2026-11-29
priority: P2
cost: M
---



## Measured

`crates/geom-brep/src/pair_section/torus.rs` `torus_torus`, the arm
`(TtStance::Parallel { .. } | TtStance::General, TorusGap::Tangent { .. })`,
returns `Components::Counted(vec![tangent_component(None, [false, false])])`:
one closed loop, no node, with `tt_critical_gap` decided `Zero`.

The fixture is `crates/sweep/tests/mate7a_torus_rest.rs`'s G1 chain
(`segment_a` × `segment_b`). The two tori have parallel axes `−y`,
rings 5 and 1.1 internally tangent at the segments' shared end `P`, and
tube 0.06. The held section reads `tangency tt_critical_gap`, margin
4.0e-11 at ε 1e-9, `nodes 0`, one `Loop`.

The carriers meet in more than that loop. Parametrize torus A at arc
offset `s` from `P` and tube angle `φ` (0 outward, ±90° at `y = ±ρ`).
`dist(·, ring B) − ρ` changes sign at:

| s | φ |
|---|---|
| ±0.05 | −90.5°, 90.4° |
| ±0.2 | −96.8°, 96.7° |
| −0.4 | −118.1°, 118.0° |

(A 0.1° scan in a short Python check, on the fixture's numbers.) So
the section is the shared meridian circle plus two curves that cross
it at its top and bottom: two nodes, one connected set. It is not a
lone loop.

## Why it matters

The value lists the component as classification data
(`NoCarrier::Tangent`). `topo` `section_cert::of_pair_section` reads any
tangency with more than a point as R-tan, so no reader was misled on
main. But `Counted` reads as a certified count, and a reader of it
(`work/tang/a-declared-seam-subtract-and-intersect-stop-at-the-fallback-extent.md`,
PR 7865's first guard) read one here. The value has no typed difference
between a count it certifies (the coaxial cylinder × sphere's one
parallel) and a stand-in. Arms that list the same stand-in shape:

- `plane_torus.rs` (the tangent touch);
- `torus.rs` `tangent_component` callers in the sphere/cylinder × torus
  and torus × torus arms;
- `cone_torus.rs`.

Where the value certifies a whole parallel it says so beside the count,
in `pair_section::coaxial_tangent_circle`.
