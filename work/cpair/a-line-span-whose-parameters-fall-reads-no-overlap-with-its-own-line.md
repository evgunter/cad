---
id: a-line-span-whose-parameters-fall-reads-no-overlap-with-its-own-line
kind: issue
title: curve_pair::meet answers a shared run with no witness for a line span whose parameters fall, over an overlap of most of a metre
status: open
opened: 2026-12-23
priority: P3
cost: M
---

Found by the `f64` differential of
`two-circles-boxed-from-a-tangent-to-a-crossing-read-one-meeting-with-the-ring-undecided`,
on main's code as on that unit's.

## What was measured

Two spans of one line at `f64`, ε 1e-9, the second's carrier stated from
another point and in either direction. Where the second span's parameters
fall (`t0 > t1`), `curve_pair::meet` answers `Ok` with `shared` set and no
witness on both, over an overlap 0.72 m long (330 of 3,481 reads with half
the second spans falling, none with all rising). That answer is documented as
"the spans share no run of the curve" (`Meetings::shared`). With the same
span's parameters rising it reads the run.

**Read:** `Span` states no order for its parameters. The walk handles a
falling span (`walk.rs`, `falls`), and `Curve3::foot_within` sorts the two;
the side of an end (`curve_pair_span_end_side`) looks to be read as if
they rise.

**Since PR 10022** the same read lists one point, an end, where it listed
none. `shared` is still set with no run, so the answer is as wrong.
`Span::witness_params` holds a foot to a falling span as to a rising one; no
row asks it to, since which order a span takes is this row's to say.

## Whether a caller makes one (2026-12-23, by reading)

**None found among the callers of `curve_pair::meet`.** Looked for: every
`meet(` and `meet_unlogged(` in `crates/` outside tests, and where each of
its two spans gets its parameters.

| caller | its spans |
|---|---|
| `geom-brep` `curve_face.rs` (`boundary`), from `topo`'s `face_boundary.rs` | the edges are stored; the swept span is its caller's, and those callers were not all traced |
| `topo` `census.rs`, `census/curved.rs`, `splitting/section_loops.rs`, `boolean/reduce.rs`, `boolean/slit.rs` | stored edges, or a chord over `(0, length)` |
| `boolean/reduce.rs` `locus_window` | a period, or a cover's range low to high |
| `topo` `ring_path.rs` | a chord over `(0, length)`, or an arc from zero or sorted; the import's split arcs were not traced further |
| `sweep` `loft/stacking.rs` | an edge spec's interval before it is stored |
| `step-import` `knot_split.rs`, `normalize/singularity.rs` | a line over `(0, chord)` or sorted; an edge spec, which `build.rs` refuses where `t1 <= t0` on a spline |

A stored edge cannot fall: check 2 refuses an interval that does not run
forward (`geom-brep` `certify.rs`, `CertifyError::IntervalNotForward`).

**Not looked at:** the callers that ask `Span` alone (`contact`, `place`,
`cross`) and never `meet`.

## Owed

Say on `Span` which order it takes. Then either read a falling span, or
refuse one at the door (`Span::new`).

**Closes when** a falling span reads as its rising twin or cannot be made.
