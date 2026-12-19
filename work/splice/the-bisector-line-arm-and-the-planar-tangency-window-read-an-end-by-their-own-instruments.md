---
id: the-bisector-line-arm-and-the-planar-tangency-window-read-an-end-by-their-own-instruments
kind: issue
title: factored_crossing's line arm and the planar lane's end_owned_tangencies each read what an end owns by an instrument of their own
status: open
opened: 2026-12-02
priority: P1
cost: M
design: true
---


Found in the review of PR 7920 (`one-end-rule-for-every-lane`) and by its fix pass's sweep, 2026-12-02. Two more readers state what a span's end owns without reading the end rule's home (`geom_brep::curve_pair::Span::place_root`).

## The bisector line arm

`topo::boolean::factored_crossing::plane_reads` reads an edge against the two bisector planes of an equal cylinder pair. For a line it reads each end's distance from each plane by `plane_side` and, where `cross` answers no crossing strictly inside, takes an end read `Zero` as the line's meeting with that plane: "a line's ends read `Zero` on it, and the endpoint posture reads them". It refuses a line whose ends straddle a plane with no crossing inside (`ClassificationInvariant`).

- Since the end rule, `cross` gives a crossing joined to an end by a run on the plane to that end (`OnSpan::Joined`), and this arm drops it as it drops a chord's end meeting. That is right only while the end's own `plane_side` reads `Zero`, which the run certifies for the carrier's end and `plane_side` reads of the vertex's point.
- The two are one fact read twice with two instruments: the run's certificate on the carrier, and the vertex's distance. In a body whose vertex stands within the band of its carrier's end they agree. The arm does not check that they do.

## The planar lane's tangency window

`topo::boolean::reduce::end_owned_tangencies` sets aside a tangency window of `cross`'s refusal that reaches an end of the span whose vertex reads on the face, where the conic's belly across the plane is decided within the zero band (`bool_plane_end_tangency`). That is the end rule for a touch, with the belly as its run's certificate and the vertex's record as the end's.

- Since the end rule, `cross` answers such a touch as the end's by its run, or in a closed span's gap as each end's (`planar_lane_rows::a_dip_within_the_band_in_the_gap_is_each_ends_touch`), so this reader is reached only by a tangency window the run's certificate did not certify: two roots the placement cannot part (`PlaceWhy::Together`), or a run whose greatest distance stands near the band's zero.
- Its premise differs from the face reading's guard: it asks that the end's vertex read on the face, where `face_reading::run_clear_of_boundary` asks that the face's boundary be clear of the run.

## What to decide

Whether each reads `place_root` and the one guard, or stays as the reading of the windows the certificate leaves, with that stated at its site. Both files are shared ground (`python3 scripts/work.py territory --files -`).
