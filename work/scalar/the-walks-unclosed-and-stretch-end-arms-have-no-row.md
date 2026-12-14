---
id: the-walks-unclosed-and-stretch-end-arms-have-no-row
kind: issue
title: The ring composite's unclosed-steep and stretch end arms state an arc no row reaches
status: open
opened: 2026-12-14
priority: P3
---

Filed by PR 9241's fix pass (`work/scalar/a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone.md`), 2026-12-14.

`crates/geom-brep/src/curve_face/composite/walk.rs` `near_end` hands each end meeting on with the arc it stands for (`Meeting::End`'s second field, read as the meeting's reach by `curve_pair::on_surface::reach_of`). Two of its arms have no row: a mutant dropping either arc leaves every row green.

- **The steep unclosed arm** (`closed` refuses on `BRACKET_SIDE`, the end reads ON): arc = the run within the band (`near_run`) × the piece's top speed, plus the band's reach past the end (`past_the_end_reach`). Instrumented scans of steep and shallow straight splines crossing a ruling's plane near their end (sines `1` to `10⁻⁵`, `10⁻¹¹` to `10⁻⁶` short of the end and past it) never reached it at `f64`: the walk closed a bracket there every time, or read the end by its continuation.
- **The stretch arm** (the end's sign not proved, its stretch's chord decided zero): arc = the stretch × the piece's top speed, plus the band's reach past the end. `prove` leaves a sign unproved only where an enclosure straddles zero, so this arm is an enclosure scalar's (`Interval`); the unit's rows run its fixtures at `f64`.

What the pin needs: a fixture that reaches each arm (for the stretch arm, an `Interval` edge whose end value's enclosure straddles zero), with a row that a dropped arc turns red.

