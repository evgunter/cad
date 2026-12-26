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

## What is owed

The fix owed is a typed split in the section result between a
component count the value certifies and a tangent stand-in, so that a
stand-in cannot be read as a count anywhere (TANG orchestrator,
2026-11-29). It covers every arm that lists a stand-in:

- `pair_section/torus.rs` `torus_torus`, the
  `(Parallel | General, Tangent)` arm;
- `pair_section/torus.rs`, the other `tangent_component` callers (the
  sphere × torus and cylinder × torus tangent arms);
- `pair_section/plane_torus.rs`, the tangent touch;
- `pair_section/cone_torus.rs`, the tangent arm;
- `pair_section.rs` `cylinder_sphere`, the off-axis touch (`Point`,
  `NoCarrier::Tangent`) beside the coaxial parallel.

It also covers the readers of `Components::Counted`:

- `topo` `boolean/section_cert.rs`: `of_pair_section`, whose touch path
  builds `Section::Touch` from the same list, and `lone_tangent_parallel`;
- `PairSection::carry`, `PairSection::counted` and `PairSection::seeds`;
- the rows that match the list: `topo` `section_cert_spline_rows.rs`,
  `sweep` `tests/nurbs_plane_guard.rs`, `geom-brep` `tests/pair_section.rs`,
  `tests/cylinder_pair_section.rs`, and the `spline_implicit` rows.

Until then, the one reader that needs a whole-section claim
(`section_cert::lone_tangent_parallel`, the no-crossings pass's junction
exemption) reads `pair_section::coaxial_tangent_circle` beside the
count. That is the pair's own coaxial pose deciding tangency along one
parallel, which for these meridians is the whole section.

## Read 2026-12-26 (nothing run)

Question: how much of the typed split exists now? A part, on the component's carrier and not on `Components`.
- `ClassCarrier::Tangent(parallel)` (`crates/geom-brep/src/pair_section.rs`) is a tangency whose locus the pose certifies. A stand-in is `ClassCarrier::Unminted(NoCarrier::Tangent)`, from `tangent_component` (`pair_section/torus.rs`). The coaxial sphere × torus, cylinder × torus and cylinder × sphere arms give the first.
- Both still sit in `Components::Counted`, whose doc says "these, and no others". The `(Parallel | General, Tangent)` arm of `torus_torus`, `cone_torus.rs`'s `KtStance::Apart(Tangent)` arm and `plane_torus.rs`'s `PtStance::Tilted(None)` arm still list the stand-in there.
- **`Unminted(Tangent)` does not itself mean stand-in.** The coaxial `Sign::Zero` arm of `torus_torus` lists `tangent_component(None, [true, true])`, which looks like one whole parallel given no carrier (`PairPose::tangent_parallel` answers `None` for a torus pair). `pair_section.rs`'s cylinder × sphere figure-eight carries it too. So the split cannot be read off the carrier as it stands.
- `section_cert::lone_tangent_parallel` no longer reads `coaxial_tangent_circle` beside the count: it reads `PairPose::tangent_parallel`, and checks the count only in a debug assertion.
- One more reader of the list, not in *What is owed*: `tangent_along_a_ruling` (`crates/topo/src/boolean/join.rs`) answers true where every listed component is `Unminted(Tangent)`, so it reads the shared marker as "a tangent ruling" and relies on the kind arm to exclude the rest.
