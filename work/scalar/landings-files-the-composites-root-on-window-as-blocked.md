---
id: landings-files-the-composites-root-on-window-as-blocked
kind: issue
title: landings files the composite's ROOT_ON window as Blocked, which a looser band moves
status: open
opened: 2026-12-14
priority: P3
---

Filed by the unit that places a kept crossing along a leg with its reach (PR 9241, `work/scalar/a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone.md`), 2026-12-14. Not measured on a fixture: read off the code.

The ring composite's walk (`crates/geom-brep/src/curve_face/composite/walk.rs`, the meeting loop after `touch`) decides a closed bracket's candidate on `ROOT_ON` (`spline_composite_root_on`); where it reads a definite sign off the surface at a bracket that is not an end, it leaves a window `MeetFault::Unsettled(Unsettled::Meter { row: ROOT_ON })`. `crates/topo/src/region.rs` `landings` files every `Door::SplineComposite` window with `MeetFault::Unsupported` or `MeetFault::Unsettled(_)` other than `Tangency` and `Crease` as `RayFault::Blocked(edge.uncrossable(SPLINE_ARC))`: "a limit … no tolerance moves" (`RayFault::Blocked`'s doc).

A looser band moves this one: its candidate then reads on, and the crossing is proposed. It carries no margin, so by `geom_core::ladder::Rung::Unsettled`'s definition (no margin, and the band moves it) it is unsettled, a class `RayFault` cannot spell: `RayFault` has no `Unsettled`, so `ray_walk::walk` never hands the ladder `Rung::Unsettled`.

Whether filing it `Blocked` is unsound is not clear: `landings`' comment ("no other path reads the edge better") holds of it, and `Blocked` ranks ahead of an in-band reading where `Unsettled` would rank after every kept reading, so the refusal a walk gives could change. Which class it belongs to, and whether `RayFault` grows the ladder's `Unsettled`, is this row's question.
