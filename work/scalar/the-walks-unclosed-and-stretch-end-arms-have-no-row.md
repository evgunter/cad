---
id: the-walks-unclosed-and-stretch-end-arms-have-no-row
kind: issue
title: The ring composite's unclosed-steep and stretch end arms, and a joined end over several roots, state a reach no row reaches
status: open
opened: 2026-12-14
priority: P3
---

Filed by PR 9241's fix pass (`work/scalar/a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone.md`), 2026-12-14; the several-roots arm added by its second fix pass.

`crates/geom-brep/src/curve_face/composite/walk.rs` `near_end` hands each end meeting on with the arc it stands for (`Meeting::End`'s second field, read as the meeting's reach by `curve_pair::on_surface::reach_of`). Two of its arms have no row: a mutant dropping either arc leaves every row green.

- **The steep unclosed arm** (`closed` refuses on `BRACKET_SIDE`, the end reads ON): arc = the run within the band (`near_run`) × the piece's top speed, plus the band's reach past the end (`past_the_end_reach`). Instrumented scans of steep and shallow straight splines crossing a ruling's plane near their end (sines `1` to `10⁻⁵`, `10⁻¹¹` to `10⁻⁶` short of the end and past it) never reached it at `f64`: the walk closed a bracket there every time, or read the end by its continuation.
- **The stretch arm** (the end's sign not proved, its stretch's chord decided zero): arc = the stretch × the piece's top speed, plus the band's reach past the end. `prove` leaves a sign unproved only where an enclosure straddles zero, so this arm is an enclosure scalar's (`Interval`); the unit's rows run its fixtures at `f64`.

- **A joined end over several roots** (`crates/geom-brep/src/curve_pair/on_surface.rs` `reach_of`, `JoinedEnd { several: true }`): the reach is the whole span's length, the run's hull being carried on the value channel only while the reach is read at `T` (the reason is at the site). No row joins several roots at an end. Tried: quadratic splines dipping across a ruling's plane twice within `10⁻⁹` to `10⁻⁶` of their end (curvatures `10⁻³` to `1`, the end on either half of the axis), on `crates/topo/src/ruled_region_rows.rs`'s cylinder door; each was set aside in band, and an instrumented `reach_of` never reached the arm. `geom-brep`'s `end_rule_rows::the_roots_at_one_end_are_one_meeting_by_the_run` joins several stated roots at the cross level, below `reach_of`.

What the pin needs: a fixture that reaches each arm (for the stretch arm, an `Interval` edge whose end value's enclosure straddles zero), with a row that a dropped arc turns red.

## 2026-12-23: what PR 9771 changed

Both arms now take `walk::outward`'s bound for their outward arc, and refuse `Tangency` where it has none; `past_the_end_reach` is gone.
- **The steep unclosed arm is pinned at `f64`**, in `crates/geom-brep/src/curve_face/composite/flattening_end_rows.rs`: its arc by `a_steep_ends_meeting_with_no_bracket_holds_the_crossing_in_its_arc`, and its refusal where `outward` has no bound by `a_steep_end_on_a_span_of_twelve_bands_refuses`. The scans above missed it; PR 9771's second review reached it 189 times (`scalar/review-recorded-end-b`). Its other refusal, an end whose own point reads in the band's gap, was never reached there and has no row.
- **The stretch arm's arc is pinned** by the `Interval` case of `an_end_meetings_arc_holds_the_exact_crossing_a_kilometre_out`. **Its refusal where `outward` has no bound is not pinned**: 45 quadratics touching a plane within rounding of their start, with no crossing past it, never reached the arm.
- **What newly refuses.** An end read ON on a carrier flat to order 4 or more (degree 5 and up) refuses `Tangency` where its side cannot be told from rounding within a width past it, though an earlier head of the PR answered it soundly: 132 census cases on a plane at `ε = 10⁻⁹`, and 102 on a 1 km cylinder. No end of degree 2 or 3 does.
- **The joined end over several roots** is unchanged.
