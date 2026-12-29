---
id: a-dual-over-an-enclosure-chooses-and-meets-on-its-value-channel-apart-from-its-base
kind: issue
title: A dual over an enclosure chooses a point apart from its base, so its value channel is not the plain-T run
status: open
opened: 2026-12-13
priority: P2
---


## Finding

**The `meet_readings` half below is done (2026-12-24, at the end); what is open is the `chosen_point` half.**

DUAL-DESIGN (`docs/DUAL-DESIGN.md`, DL1 as the page stood then; its opening now): "a `Dual<T>` is the tangent bundle of the `T` build — its value channel IS the plain-`T` run bit-identically". Two `Real` doors that `Interval` overrides are left at the trait default by `Dual<T, D>` (`crates/geom-core/src/dual.rs`, `impl Real for Dual`), so at `Dual<Interval>` the value channel answers something other than `Interval`'s door:

- **`Real::chosen_point`** (`crates/geom-core/src/real.rs`; `Interval::chosen_point` in `interval.rs`). `Interval` answers the enclosure's midpoint as a point box. The default, which the dual takes, answers the value itself, so the dual's value channel keeps the whole enclosure. Its reader is a face's anchor (`geom_brep::surface_anchored_at`).
- **`Real::meet_readings`** (`real.rs`; `Interval::meet_readings`). `Interval` answers the intersection of the two readings. The dual answers `first` alone; the trait doc states that ("`Dual<T>`: the default, `first` alone").

**Measured** on the base of `scalar/a-dual-squares-through-its-base` (`3220734c95f`), by a throwaway row, not committed. The input was `x = [0.1, 0.30000000000000004]` with a tangent of one:

| door | `Interval` | `Dual<Interval>`'s value |
|---|---|---|
| `chosen_point(x)` | `[0.2, 0.2]` | `[0.1, 0.30000000000000004]` |
| `meet_readings(x, [0.2, 0.5])` | `[0.2, 0.30000000000000004]` | `[0.1, 0.30000000000000004]` |

The same throwaway row found `scale_pow2(0.25)`, the third door `Interval` overrides and the dual does not, equal on that input. `Interval`'s override is the general product outside its exact arm, so this row does not cover it.

## The question

What each door answers on a dual's tangent once its value is `T`'s:

- A chosen point is a choice of a point in the enclosure, not a function of the inputs, so it is not clear what its tangent is. The default keeps the lane's derivative; `Real::chosen_point`'s doc says so.
- The meet of two readings of one real: each reading's tangent is the derivative of that same real, which suggests `first`'s tangent with `T`'s meet on the value. The two readings' tangents need not be equal, though.

`Sym<T>` takes `T`'s meet on its value channel and the default `chosen_point`. DL1 does not cover `Sym`.

## Readers

These callers read a different value at `Dual<Interval>` than at `Interval`:

- `chosen_point`: `geom_brep::extent` (`at.map(Real::chosen_point)`).
- `meet_readings`: none since 2026-12-24.

## Adjudicated at filing (2026-12-13, the SCALAR orchestrator)

**P2, not P1.** PR 9137's review found that production reaches both doors at `Dual<Interval>`:
- the anchor through `topo::props::face_anchored`;
- `meet_readings` through the `geom_brep` readers listed above;
- `editor-core` seeds certified sensitivities there.

It found no reader that compares the dual's value against the `Interval` build, so the row rests on DL1's letter, not on a wrong answer observed.

**The `chosen_point` half moves with BOXFINISH's open PR 9047.** That PR deletes `Real::chosen_point` and reads the anchor's place through `topo::AtRestPolicy::anchor_place`. The door is `None` at a dual, and its doc states as intended that "the anchor is the value itself, read whole, so at `Dual<Interval>` the slid datum carries the anchor's whole width". The gap survives under the new name, and that doc and DL1 read it in two ways.

Once 9047 lands, re-point this half to `anchor_place`. The question becomes whether DL1 governs that door. The seam note is on PR 9047's thread.

Since `nearpoint/cylinder-axis`, that door has no reader (PR 10382, 2026-12-24): a cylinder face, its last one, reads its stored axis origin and slides nothing. Its removal is filed as `work/leafrecord/the-anchors-place-door-has-no-reader-since-a-cylinder-face-reads-its-stored-origin.md`, and this half goes with it.

The `meet_readings` half is untouched by 9047. `real.rs` states the dual's `first` as a written choice ("`Dual<T>`: the default, `first` alone").

## 2026-12-24: the `meet_readings` half is done

`Dual::meet_readings` answers `T`'s meet on the value channel, as the page's
opening asks ("its value channel **is** the plain `T` run, bit for bit"; DL1
is the rule that a dual never certifies). The tangent is `first`'s, poisoned
where the met value is. The two tangents are not met, since at some callers
the readings are one real only for a unit axis or a rotation's frame. Rows in
`geom-core`: `a_dual_over_an_enclosure_meets_two_readings_through_its_base`
and `a_meet_with_a_poisoned_reading_poisons_the_tangent_too`.

The adjudication above found no reader that compares the dual's value with the
`Interval` build. There is one: `topo`'s
`at_a_dual_a_pierce_of_a_spline_face_answers_as_its_base_build`, which went red
on the at-rest gate's branch once a plane's normal was a meet there.

**What stays open** is the `chosen_point` half, whose door is
`topo::AtRestPolicy::anchor_place` now.
