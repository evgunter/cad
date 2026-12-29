---
id: the-recording-scalar-has-no-ssi-lane
kind: issue
title: The recording scalar has no SsiLane: Probe refuses GermSectionUnbuilt NoLane where f64 marches, and the door census admits no door formed at f64 and Probe
status: open
opened: 2026-10-27
priority: P3
cost: E
---


Found by the dual review of `the-section-of-a-surface-pair-is-one-object`
(PR 5872, 2026-10-27).

## Measured

- `topo::AtRestPolicy::ssi_lane` is `None` at `geom_core::Probe`
  (`crates/topo/src/props.rs`), as `offset_fit_lane` and `section_lane`
  are, the marches being written at `f64` alone. So a Boolean whose
  crossing cylinder × sphere pair needs a carrier refuses
  `GermSectionUnbuilt { why: NoLane { scalar: "telemetry probe" } }` at the
  recording scalar, where `f64` marches it. The recording scalar is
  documented to carry exactly what `f64` carries.
- A lane at `Probe` is a second constructor of `SsiLane`
  (`SsiLane<Probe>::probed`, holding a march that reads the pose's
  values at `f64` and lifts the fitted branches back). It was written in
  the review's fix pass and taken out again, because the door census
  (`crates/topo/tests/certified_enclosure_impl_census.rs`) admits no
  such door: `every_door_fn_pointer_field_is_written_by_its_constructor_alone`
  requires each fn-pointer field written once, in a door's one
  constructor, and a door's `Formed` is either every certifying scalar
  or `f64` alone. A single constructor generic over a sealed "marches"
  trait is read by the door reader as an unbounded door, which agrees
  with neither.

## What a fix has to supply

The census taught a third shape, a door formed at `f64` and the
recording scalar, with one constructor per scalar and the wiring helper
pinning each, and then `SsiLane<Probe>::probed` restored (its body is in
PR 5872's history). Cost E: a `Formed` variant, its reader row and the
lane.

Moved from SECTRUNG to SECT on 2026-11-02, by `git mv`, when SECTRUNG merged back into SECT: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so SECT and the three tracks cut from it (SECTTAIL, SECTRUNG, SECTSITE) came in under one budget.

## A second witness: the lily's lantern weld (SECTCONE, 2026-12-17)

`demos/tour` `lily::wall_probes::<Probe>`'s wall 2 (`union(lant, arch)`)
refuses `CurvedPairUnsupported { site: InteriorLoopGuard, kind: Cone,
other_kind: Torus }` at every ε. At `f64` it welds. The guard's verdict on
the neck cone × arch torus pair (pose `ConeTorus` `Apart(Transverse)`,
the march's) is `Err(NoLane("telemetry probe"))`: the section table's
carry refuses `NoLane`. The K sweep holds this as a `pinned_stop` on
`lily_walls` (`demos/tour/src/probe.rs`), which cites this row and goes
red the day the weld builds at `Probe`. Measured by SECTCONE's
lantern-weld lane (PR 9518), whose other axis, ε 1e-6 at `f64`, had a
different cause.

## The witness's operand changed (DEMOS, 2026-12-26)

Wall 2 is `union(lant, stem)` now, the lantern against the glued stem (PR 11511); the pin in `demos/tour/src/probe.rs` reads "the lantern welds onto the stem". The neck cone × arch torus pair is the same. The `Probe` sweep was not run on that change.

## What the pin hides from the k-lint rows (DEMOS, 2026-12-26)

While `lily_walls` is pinned, the K sweep records NOTHING of it: `pinned_stop` (`demos/tour/src/probe.rs`) drops every sample of a scene that stopped, those of the walls before the stop included. So a fresh sweep reads zero for every `demo/lily_walls` count, at every ε, and **that zero is not a fix**. A row whose counts are `demo/lily_walls`'s can be measured again only once the weld builds at `Probe`, or by a sweep that keeps a stopped scene's samples.

`demo/lily`, the plant itself, is not pinned and still records. PR 11511 changed what it records: `plant` unions the stem's two tubes, where only `demo/lily_walls` did (as wall 1); the short leaves' walls are tori and not splines; and two of each three sepals and pre-tepals are moved copies of the first. `demo/lily_walls` starts from the same plant, so its counts from before that PR are of other bodies too.
