---
id: the-walks-reach-and-the-solved-doors-are-two-types
kind: issue
title: A searched crossing's reach is two types: the walk's Along before the door, the door's Reach after it
status: open
opened: 2026-12-03
priority: P2
---


Found by the two reviews of PR 7746 (the crossing-parameter unit, `a-crossing-parameters-check-bounds-across-the-face-and-its-readers-decide-along-the-edge`), their s1 and S1; filed by that PR's fix pass, 2026-12-03.

One quantity, how far along its carrier another candidate a searched crossing's check would admit lies, has two types:

- `geom_brep::curve_face::Along<T>`: what a searched door's walk states, before any band is chosen and before any check runs. An arc at `T`, a lever (carrier length per metre of the band) and the parameters that hold every candidate. The table's placement decides on it at `T` (`Along::decide_every`: a proposal against a span end, against a crease, against another root).
- `geom_core::solved::Reach`: what the solved door makes of it when it admits the value at a band, `across` and `along` in metres at `f64`. A reader that takes a band and not a margin moves the band by it (`Reach::bands`, `decide_reaching`; `topo::contain::placed_within_reach`, `spline_face::settle`).

After the fix pass the second comes from the first through the door and nowhere else at a certifying scalar (`NurbsLane::admit_stored` hands `Along::metres` to `decide_admit`, and `Stored` keeps the `Reach` it returns). The two decide at one tightness: `decide_every` reads `chord − reach` past the band and `chord + reach` within its zero, as `decide_reaching` does.

What stops one type in that pass:

- **The placement runs before the door.** `cross::place` decides on proposals, which no check has admitted and which are never `T`s a body stores. A `Reach` is made only by a check, so the placement has none to read.
- **The placement decides at `T`.** At an enclosure scalar the arc is an enclosure of every member's, and `decide_every` decides the margin there. `Reach` is `f64`, because a `Band` is, and `Reach::bands` can only move a band by a number: its reader gets the upper end (`Along::metres`).
- **The windows need the parameters.** A refusal over a crossing's candidates records the stretch of the span that holds them (`Along::over`), which is the carrier's and has no meaning in `geom-core`.
- **At a dual no check runs**, so its reach is the base build's stated again (`Reach::restated`, called by `Bounded::candidates` for `Bounded::Lifted` alone). A reach there that is not finite surfaces at the reader as `contain::BeyondReach` (`Reach::bands` forms no band), where a certifying scalar's door refuses `Unadmitted::Unbounded` before anything is stored: one body, two refusal types by scalar. Both refuse; neither is reached by a row.

What one type would take: a reach generic in its scalar that `geom-core` owns, with the band's zero applied late (`arc + zero · lever`), a `decide_reaching` that reads it at `T`, and `Reach::bands` reading its upper end; `curve_face` would keep only the parameter stretch beside it. `spline_face::ChartMeeting::reach` and the dual's lift would then hold the same type as the composite's proposal.
