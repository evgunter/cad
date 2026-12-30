---
id: a-touch-arc-past-a-whole-turns-seam-is-read-on-one-side-outside-the-face-reading
kind: issue
title: A touch's arc that runs past a whole turn's seam is read on one side of it everywhere but the face and stretch readings: reduce's touch reading clamps it to the span
status: open
opened: 2026-12-30
priority: P2
cost: M
---



Filed by the plane-cylinder-own-region unit's fix pass (PR 12113), from its review's finding 4 and two style notes (by inspection; no row reaches it yet).

## What

`geom_brep::curve_face::Touch::arc` (`crates/geom-brep/src/curve_face/pose.rs:190-197`) holds "every parameter on the span ... whose point is within the band of the surface". At a whole turn's seam that is untrue as spelled: the touch's `at` lies near one end, its arc `(at − half, at + half)` runs on past that end, and the span's points within the band just inside the other end are the arc's copy a turn on, which the spelling does not hold.

PR 12113 reads both sides in two readers alone:

- `crates/topo/src/boolean/face_reading.rs` `face_crossings`, the touch at an end of the span: each copy of the arc a turn either way, its part inside the span (the row `face_reading_rows::a_whole_turns_seam_touch_is_read_on_both_sides`);
- `crates/topo/src/boolean/stretch_reading.rs` `at_both_ends`: a boundary meeting the pass names at one end of a whole turn is listed at the other too.

Every other reader reads one side:

- `crates/topo/src/boolean/reduce.rs` `touch_inside` (`:3235`, the window read at `:3285`) pushes the arc as spelled and hands it to `face_reading::window_off_face`, whose `RunWalk::new` clamps it to the span (`stretch_reading.rs`, the window's `later`/`earlier` clamp): the part past the seam, which is the span's other end, is never read against the face. A face that holds that side only could be read off.
- The inside touch arm of `face_crossings` (`face_reading.rs`, `(OnSpan::Inside, MeetingKind::Touch { arc })`) reads the arc as spelled; an inside touch's arc can reach an end of a whole turn too.
- Other readers of a touch's arc: `crates/topo/src/census/stands_on.rs:574`, `crates/geom-brep/src/curve_face/cross.rs:982`, `crates/geom-brep/src/curve_face/carrier_distance.rs:1997`.
- Readers of the boundary pass (`located`, `located_stretched`) other than the stretch reading, none of which lists the twin at a whole turn's other end: `crates/topo/src/boolean/overlap.rs:1205`, `crates/topo/src/line_runs.rs:401`, `crates/topo/src/boolean/face_reading.rs:915` and `:1274` (through `crates/topo/src/face_boundary.rs:142`, `:167`).

The copies in `face_crossings` are hand-rolled at `−P`, `0`, `+P`; `geom_brep::curve_face::on_span` (`crates/geom-brep/src/curve_face.rs`, `pub(crate)`) already copies a window by every period that reaches the span, with band-decided gaps (`window_rows.rs`'s `a_span_of_several_turns_holds_every_turns_crossings` names "copied only a turn either way" a defect). The cure may belong in one place: the pose spelling a seam touch's arc as its pieces on the span, or the boundary pass listing the twin, rather than in each consumer.

## Done when

Every reader above reads a touch's arc, and a boundary meeting, on both sides of a whole turn's seam (or the producer spells them so), one copy rule serves them (`on_span`'s or its like), and a row reaches `touch_inside` at a seam with the face on one side only, red where the arc is read as spelled.
