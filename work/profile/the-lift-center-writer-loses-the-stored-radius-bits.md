---
id: the-lift-center-writer-loses-the-stored-radius-bits
kind: issue
title: a pinned lift writes arc_to(Center), whose lowering stores the radius as the rim at the start, so a half-disc's lift fell from bit-identical to value-equal
status: open
opened: 2026-10-06
priority: P3
cost: M
design: true
---


`lift::chain_form` (`crates/profile/src/lift.rs`) writes an undeclared
arc as `Step::ArcTo(ArcData::Center { c, winding, target })` about its
stored centre. Since 5b (#3774), the `Center` mode's one conversion
(`path::center_arc`) stores the radius as `‖a − c‖`, the rim at the
arc's start, and the sweep as `4·atan(σh/(r + σp))` off the chord. That
is the authored shape of a `Center` arc, but it is not the stored
radius bit for bit. So a table whose stored radius is not exactly that
rim replays value-equal.

`crates/profile/tests/lift_census.rs` moved two loops, `half_disc` and
`half_disc_undeclared`, from `Bits` to `Value`, and the tally of
bit-identical lifts fell from 7 to 5.
`an_undeclared_cocircular_run_lifts_as_the_declared_joint` now reads
`Fidelity::ValueEqual`.

Before 5b these were bit-identical because the lift's replay
re-lowered from the chord, as the table's arcs had been. A lossless writer needs a
program step that carries the radius, such as a `Center` spelling with
the radius as data. That is a question for the program vocabulary
(unit 6, `pncad-surface-for-canonical-segments`, owns the surface) and
not a fix pass.

## Re-homed at PATHS's close (2026-10-21)

Moved from `work/paths/` to PROFILETAIL (`work/profiletail/`) when PATHS closed. PATHS's live rows went to four programs opened at this close and cut along the priority seam (PROFILE, PROFILEREST, PROFILETAIL, PROFILEPROSE; `docs/doc-ledger/paths-leaves-the-tracker.md`). The item's id, content and history are unchanged.

Moved from PROFILETAIL to PROFILE on 2026-11-20, by `git mv`, when PROFILETAIL merged into PROFILE: PROFILETAIL held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one PROFILE carries.

## The same writer takes its winding off the stored number (2026-12-06)

Found by PR 8365's review (BOXFINISH arc-turn). The `Center` step this
row describes takes its `winding` as `if arc.sweep > 0.0 { Ccw } else
{ Cw }` (`lift::chain_form`, the `Segment::Arc(arc) =>
Step::ArcTo(ArcData::Center { .. })` arm): a sense read off a stored
arc's `f64` number with no gate, a zero sweep falling to clockwise.
Pre-existing, `f64`, a development-side writer; a stored arc has no
decided turn to read instead, so the fix rides on what this row
decides for the writer (a step that carries the stored sweep, whose
sign is then the datum's own, needs no sense read at all).
