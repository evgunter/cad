---
id: the-narrow-phases-axis-key-drops-duplicate-normals-by-exact-bracket-so-the-lanes-read-different-axis-sets
kind: issue
title: The narrow phase's axis key drops a duplicate normal only where its brackets are bit-equal, so f64 and the box lane read different axis sets and log different bool_pair_gap runs; both scalar-free keys measured cost 3.5x the reads
status: closed
opened: 2026-12-13
priority: P1
cost: M
branch: boxes/axis-key
closed: 2026-12-23
---


Found by BOXFINISH's lane-partings unit (2026-12-13). This is where
`axis_projection` parts at the nominal once the census's `toward` is
repaired. The parity test
(`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`)
pins it here: `f64` logs `bool_pair_axis` where the box lane logs one
more `bool_pair_gap`.

**The site.** `topo`'s `separating::operand_axes` passes
`boxes::axis_key` to `face_axes`, which keeps one axis per key up to
sign. The key is the normal's three brackets. Two faces' normals that
are bit-equal at `f64` are one axis there. At the box lane their
enclosures differ by rounding (each comes from its own computation), so
they are two axes, and the box lane reads one more separating direction
per such pair. Demonstrated by running: with no key at either lane, the
pin moves on to the next difference.

**Two final states were measured.** In both, the key does not depend on
the scalar. The corpus is the 37 witnesses the parity test drives;
counts are the `f64` witness's `bool_pair_gap` decisions, and times are
for one run of all 37 in series:

| key | `bool_pair_gap` at `f64` | at the box lane | time |
|---|---|---|---|
| today's (brackets) | 550 | 709 | 906 s |
| the face's surface record (body, `SurfaceKey`) | 1,909 | 1,909 | 883 s |
| none at either lane | 1,909 | 1,909 | 946 s |

The two scalar-free keys read the same set: no two faces of these
operand pairs share a surface record. Each costs about 3.5 times
today's `f64` reads (+247%), against the unit's bar of about 5% more.
Almost all of it is `axis_projection` (326 → 1,439); the rest is
`revolves_on_one_axis` (96 → 240), `die_composed_tour` (84 → 147),
`die_tool` (24 → 42), `boss_union` (12 → 27), and `die_pips` and
`die_composed` (4 → 7 each). The time did not move outside noise. So
neither was built, and the pin stays.

**What is left to weigh.** A key that is scalar-free and still merges
parallel planes of different records. One option is the normal read
at the scalar's own point (`f64`'s value, an enclosure's middle): that
reads alike at a zero-width box, but over a wide box two axes could
merge whose enclosures differ by more than rounding. That is sound,
since dropping a candidate only costs the reading along it. Another
option is a structural one: coplanar faces' records joined where a
plane is minted. Measure either against the 550 above.

Behind this parting, `axis_projection`'s next difference is
`work/cpair/the-pose-screens-clear-margin-sits-on-the-band-edge-so-the-lanes-log-it-differently.md`
(measured with this one probed away). When this row's repair removes
the pin, the pin moves there.

## Closed (2026-12-23)

`topo`'s `separating::face_axes` now keeps one axis per direction, for
every caller, and reads the same set at every scalar over a nominal box.
Two normals are one direction where the sine between them, levered at
the diameter of a ball about the faces given, reads Zero: reading one
for the other moves a gap there by at most ε. The reading is off the log
(ledger row F60). The key and its function pointer are gone.

Both leads were dropped. A normal read at the scalar's own point still
has to be compared, and an enclosure's middle and the `f64` value differ
in the last places, so bit-equality of points parts the lanes as the
brackets did. Joining coplanar faces' records leaves a box's opposite
caps two axes, which are one direction on two planes.

`axis_projection` reads 326 `bool_pair_gap` at both lanes (326 and 485
before). The one difference left there is a re-chart's dropped rows, and the parity
test's pin moved to
`work/topo/a-re-chart-keeps-a-restated-edges-rows-by-same-value-so-the-symbolic-scalar-drops-them.md`.

**A limit, over a wide box.** A leaf keeps axes its witness merges
wherever the symbolic tier does not prove the normals one direction, and
such a leaf parts from its witness:

- two normals that truly differ by less than ε, whether they turn with
  the driven variable or stand still while it drives only a size (a
  constant tilt of ε/100 reads 5 axes where `f64` reads 3);
- any pair where nothing is proved: a plain wide `Interval`, or the
  symbolic scalar past its budget. One turned cube taken twice reads 12
  axes there, where the bracket key read 3.

`separating::tests::a_wide_box_keeps_axes_its_witness_merges` pins it.
None is known in the corpus;
`work/attempts/a-parted-leaf-panics-once-its-known-causes-are-closed.md`
names the class.
