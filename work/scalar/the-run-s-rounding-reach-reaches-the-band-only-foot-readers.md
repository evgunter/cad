---
id: the-run-s-rounding-reach-reaches-the-band-only-foot-readers
kind: issue
title: The run's rounding reach R reaches the band-only foot readers
status: open
opened: 2026-12-14
priority: P2
---


Owed by PR 9203 (`one-foot-on-a-carrier`). The one foot (`geom::one_foot`) is posed at `f64` against the run's rounding reach `R` (`geom_core::Tol::rounding_reach`): its lever `L ÷ s` within `R` is steep, and its bracket is two adjacent floats. Only the re-anchor holds a `Tol` (`topo::replace_face::plan_reanchors` and `read_ends`, through `geom_brep::SplineFoot::carrier_foot`). Every other reader of a foot holds only a band and passes the session box (`geom_core::tolerance::SESSION_BOX_EXTENT`) in `R`'s place:
- `geom::Curve3::foot`, `foot_within` and `on_carrier` (`crates/geom/src/curves/on_carrier.rs`, `Curve3::settle`);
- `geom_brep::curve_pair::Span` (`span.rs` `foot`, `read`, `place`, `contact`, `past_by`), through `Curve3::foot_within`;
- `geom_brep::pair_section`'s `polished` (`crates/geom-brep/src/pair_section.rs`).

A carrier whose hull reaches past the box poses shallow on these paths even where its foot is steep against `R`: its bracket's ends are decided past the band, its reach is about twice the escalation, and a point on it reads the straddle rather than `On` (`geom` `on_carrier::rows::a_carrier_past_the_box_reads_a_point_on_it_conservatively`, and the thin-ellipse row in `geom-brep` `curve_face::rows`). The answer is conservative. What it takes: `R` handed down to these readers, which lands with ONEROUND's `Tol` threading (`oneround/conic-distance-walk-wip`), not by threading it here.

Rows that read a carrier past the box on these paths and refuse where `R` would read them, re-pinned by PR 9203: `curve_pair::thin_far_rows`' two counts (928 of 1024; 384 of 512), `curve_pair::arc_held_rows`' `FOOT_REACH` poses, and the past-box pins in `on_carrier::rows`, `curve_face::rows` and `pair_section`. Each re-pin's doc names this row; each moves back when `R` reaches the reader.

## What a user meets (2026-12-26, `curve/four-mints`)

**Two equal rods a hair off parallel refuse every Boolean.** Unit rods 20 and
24 long, their axes 1 apart at mid-length and closing at `φ`, in the axes' own
plane. At ε 1e-9 union, intersect and subtract, in both orders, build at
`φ = 1e-2` and refuse at 1e-3 and below (main at `d807b919ec` was run at 1e-4
alone, where intersect refuses alike), with `Coincidence(Section, Moot)` on `geom::CarrierRead::Gap`,
an enclosure of `[0, 2.5e-8]` to `[0, 4e-8]`.

**The cause is this row's.** The walls meet in an ellipse of semi-axis `2/φ`,
and a pierce of a rod's rim is read against it (`Curve3::foot`, then
`Foot::on_carrier`). `settle` (`crates/geom/src/curves/on_carrier.rs`) passes
the session box for the run's `R`, so past a semi-axis of about 1 km the foot's
bracket reads shallow, is widened to where its residual is decided past the
band, and lengthens the gap by that width. The refused margin moves with ε in
proportion (3e-10 at 1e-11 to 3e-6 at 1e-7).

**Run as an experiment, not proposed**: with that one constant taken out, all
six operations build at `φ` 1e-3, 1e-4 and 1e-5. 1e-6 and 2e-7 still refuse, for
`work/curve/a-tilted-sections-second-stretch-in-the-box-is-placed-at-the-semi-axis.md`.
