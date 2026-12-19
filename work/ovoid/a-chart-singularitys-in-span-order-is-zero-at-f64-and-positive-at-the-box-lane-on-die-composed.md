---
id: a-chart-singularitys-in-span-order-is-zero-at-f64-and-positive-at-the-box-lane-on-die-composed
kind: issue
title: chart_singularity_in_span decides an edge's end gap Zero at f64 and Positive at the box lane on die_composed's Fillet, so the lanes part there once the Fillet builds at the box lane
status: closed
opened: 2026-12-13
priority: P1
cost: E
closed: 2026-12-15
---


Found by BOXFINISH's lane-partings unit (PR 9112, 2026-12-13); the
cause was traced by that PR's review with a probe at `nearest_on_edge`.

`die_composed`'s witness and its replay on the zero-width box at the
nominal part in the Fillet's row. `f64` logs `chart_singularity_in_span`
Zero (Check), and the box lane logs it Positive. The parity test
(`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`)
pins `die_composed` here.

**The cause.** `chart_singularity::nearest_on_edge` reads its foot
through `chart_singularity::foot`, which is `Curve3::nearest` (`geom`'s
`curves/on_carrier.rs`, conic and onecopy ground). In this row, 11
points lie on a circle edge's axis, where the angle is undefined:

- at `f64`, `Curve3::nearest` reads the seed, `t = t0` exactly
  (`Azimuth::near` reads the zero direction as `from`). The
  `strictly_inside` read of that edge's start gap (`prove` on
  `Span::end_gap`) is then Zero;
- at the box lane it reads the whole turn, `[π, 3π]`, so the gap is
  Positive.

Both lanes then answer Off. So the parting comes from a parameter one
lane reads exactly at the edge's end and the other as a whole turn.
`strictly_inside` itself reads each answer correctly. This is the class
PR 9112 repaired at `Foot::nearest`, at a sibling reader that the PR
left as it was:
`work/conic/curve3-nearest-reads-an-axis-points-parameter-as-its-seed-at-f64-and-a-whole-turn-at-an-enclosure.md`.

**What this row owes once that one lands:** none of the reading here is
wrong. The row closes when `die_composed` records alike, or it carries
whatever difference stands next.

## 2026-12-14: narrows with `conic/axis-nearest` (CONIC lane)

**The `die_composed` instance is gone.** The parity test now reads
`die_composed` alike at the nominal, so its pin is struck, and
`die_fillet` stays alike. The change:

- `Curve3::nearest` is one three-way door. Where the point's computed
  direction about a circle's centre has no angle to read
  (`Azimuth::is_undirected`, the rule `Azimuth::near` reads), it
  answers `Nearest::Every` with the point's one distance.
- `chart_singularity::nearest_on_edge` decides such an edge on that
  distance. It names no parameter and reads no end gap.

On `die_composed`, each of the 11 points lies on its axis with an
in-plane offset of exactly zero, so both lanes read `Every` and log
`chart_singularity_on_boundary`.

**What stays is the same reading on a circle whose frame is not a
coordinate frame.** There, `centre + h·axis` formed in doubles stands
about `1e-16` off the axis:

- at `f64` the direction has an angle, so the reading takes a foot and
  reads its end gaps;
- the zero-width box reaches the axis and is read on its one distance.

The records part, and the answers agree (Off). Measured by the review
of PR 9222 (`conic/review-9222`, `analysis/conic/review-9222/`):

- tilted-axis cases that part: 57 of 480 (24 on `main`);
- z-axis cases that part: 0 of 480 (10 on `main`);
- `place_on_boundary`: 108 of 900 cases record differently, all on the
  tilted frame (450 of the 900 were tilted).

These figures hold at `4f33771`, where the direction test reads each
component, not the squared length. An intermediate head that read the
length at an enclosure parted 15 more z-axis and 6 more tilted cases at
`ρ = 1e-300`; that is repaired, and the review's differential re-run
here reads the earlier figures again, with 0 of 8,400 answer kinds
moved against `main`.

This is C6's principle applied to a direction's zero test, not C6's
letter (`crates/geom-brep/README.md` C6 is about a carrier's
combinatorial structure). The zero test is a decision read off the
values at a point scalar and certified for every member at an
enclosure, so by design the lanes part at the rounding shell of a
direction. Whether parity should hold there is filed as
a question on this slate:
`work/ovoid/a-point-on-a-circles-axis-as-doubles-compute-it-parts-the-lanes-on-a-tilted-frame.md`.

The row stays open on that reading.

## Closed (2026-12-15)

The row's own close condition holds: `die_composed` records alike at the
nominal on main (`the_lanes_record_alike_at_the_nominal_interval.rs`
reads `die_composed` and `die_composed_tour` `=> None`, since PR 9222).
The difference that stands next, the rounding shell of a direction's
zero test on a tilted frame, is its own row on this slate
(`a-point-on-a-circles-axis-as-doubles-compute-it-parts-the-lanes-on-a-tilted-frame`,
P2 M), so this row no longer carries it.
