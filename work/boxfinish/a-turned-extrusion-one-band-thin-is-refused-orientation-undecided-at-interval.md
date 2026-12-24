---
id: a-turned-extrusion-one-band-thin-is-refused-orientation-undecided-at-interval
kind: issue
title: At Interval a slab a band or two thin, extruded in a turned frame, is refused at the finish as OrientationUndecided: no aimed ray reads and its volume's enclosure holds zero
status: open
opened: 2026-12-22
priority: P3
cost: M
---

Found by EMBED's thin slab lane (`embed/thin-slab-trace`) while it took
the turned slabs of
`crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs` past the
extrude door.

**What happens.** At `Interval`, ε 1e-9, K 10, the rectangle
`2 × 1.5·K·ε` on a sketch plane turned 0.7 about `(1, 2, 3)`, extruded
along the normal by `h·K·ε`:

| width | h | finish |
|---|---|---|
| `1.5·K·ε` | 1.01, 2 | `OrientationUndecided` |
| `1.5·K·ε` | 10, 1000 | finished |
| `1000·K·ε` | 1.01 | finished |
| 1 | 1.01, 2, 10 | finished |

A lean of `0.9·ε` changes none of them. So it takes both widths within a
few bands. The slab is a valid body: at `f64` the same extrusion
finishes, and at `Interval` the as-built slab finishes and is then turned
(`AtRestBody::moved_by`) without refusing.

**The payload** (`f = 1.002`, `h = 1.01`, lean `0.9·ε`): six rays aimed,
six set aside, three `Corner` (the gap, 4e-9 to 9e-9, in the band of
`side_at_infinity_vertex`) and three `Graze`. The volume reading that is
left (`positive_volume_exact`, `crates/topo/src/props.rs`) encloses
`[-4.28e-14, 4.32e-14]` where the true volume is `2.0e-16`.

**Not traced:** where the volume's `4e-14` enters. The body stands within
a few units of the origin, and the reading holds at a hundred times the
volume. `check-7s-volume-reading-is-loose-over-a-box` (closed) is the same
reading over a wide box; here nothing is boxed and the width is the
turned frame's rounding.

**What it costs.** The refusal is typed and errs safe. A thin needle
extruded in place in a turned frame has no `Interval` body.
