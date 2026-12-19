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
