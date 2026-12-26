---
id: separating-axis-reads-swallow-their-unit-escalations
kind: issue
title: separating.rs drops an undecided axis with .ok() and leaves its escalation on the log
status: open
opened: 2026-10-14
priority: P2
cost: E
---

Found by PR 5140's review (style Q1, class sweep), filed by its fix pass.

Two candidate-axis reads in `crates/topo/src/boolean/separating.rs` turn
a refused unit decision into "no axis" with `.ok()`, and splice nothing:

- `planar_axis` (~:139): `UnitVec3::levered(n.vec(), PAIR_NORMAL, band,
  (hi - lo).norm()).ok()`.
- `apart` (~:193): `UnitVec3::new(q - p, PAIR_AXIS, band).ok()` for the
  axis between the two anchors.

When the band leaves the length in band, the decision records an
escalation on the open `k_stats` frame, and the read then answers
`None` and the caller tries the other axes. The repo's convention for a
read whose undecided outcome is overruled is `k_stats::detached` plus
`splice_superseded` (`rim_wedge.rs`, `boolean/carrier_eq.rs`,
`boolean/contact_verify.rs`; PR 5140 does the same in `boxes.rs`
`face_box_rule`).

**Whether the outcome rests on it — not decidable at the site.** If
another axis certifies the pair apart, the outcome is definite and the
escalation is superseded, so it should not stay on the log: the
subdivision driver would read it as the node's cause. If no axis
certifies, `apart` answers `false`, and the dropped axis is one reason
the pair was not separated, so the escalation is arguably live. A fix
probably wants `apart` to splice the undecided-axis logs superseded on a
`true` answer and normally on `false`, the same shape as `rim_wedge`'s
`same_circle` loop. `face_axes`, which collects `planar_axis`
results, needs the same look.

## Slate triage (2026-10-26, CLEAVE)

- Banded P2: an overruled unit decision's escalation stays on the log the subdivision driver reads: interval and error propagation, P2 by `work/README.md` Priority.
- Priced `E`, the effort the body describes.
- Moved to HONEPAIR (`work/honepair/`) by `git mv`, id and body unchanged: the P2 track opened for one verdict decided on one margin at its own reach: rows that decide two margins one at a time, compose two readings, or lever a reading at the wrong extent. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

Moved from HONEPAIR to HONE on 2026-11-20, by `git mv`, when HONEPAIR merged into HONE: HONEPAIR held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONE carries.

## Read 2026-12-26 (nothing run)

The file is now `crates/topo/src/separating.rs`, and the two reads differ.

- **The anchor axis is answered.** `parted_by` (which `apart` calls) tries
  its directions inside `k_stats::read_in_turn(SeparatingRead::Apart, ..)`,
  the `UnitVec3::new(q - p, SeparatingRead::Axis, band).ok()` read among
  them. Its doc says the record holds the answer and none of the directions
  tried, and the escalation only where none parts the two: the behaviour
  this row proposes.
- **`planar_axis` still ends in `.ok()`**, outside any such turn, since the
  axes are made before the pair is read. `OperandAxes::of` wraps
  `face_axes` in `unlogged_but_escalations("F61", ..)`, so a normal's
  escalation stays on the record on purpose (its doc: a narrower box may
  read it and offer the direction), whether or not a pair is then parted.
- `touching_axes` has the same `.ok()` on `SeparatingRead::Axis`; the row
  does not list it.

What is left is whether `planar_axis`'s escalation can arise: the doc on
`a_planar_faces_normal_is_levered_at_its_extent_from_below` argues that on
a built face it cannot (unit normal, certified edge longer than the band).
