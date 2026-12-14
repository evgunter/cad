---
id: a-curved-edge-that-is-no-circle-is-read-through-its-pieces-bulge-so-a-strip-narrower-than-it-has-no-near-run
kind: issue
title: An ellipse, spiric or spline edge is read through its pieces' bulge, a spline's through its net: a strip narrower than the bulge reads a near run of zero and its pair cannot certify
status: closed
closed: 2026-12-14
opened: 2026-11-30
priority: P1
cost: M
---

**Closed: superseded** (2026-12-14). `Strangers::near_from_edge`, `SPLINE_HALVINGS` and the tour guard it cites are not on the head. A curved part is now read by `topo::clearance::part_distance::distance_to_face`: `geom_brep::NearRun` cuts the part's pieces (each its chord fattened by its bulge, re-read at every cut) against the other face's boundary up to `RUN_CUTS / 4` cuts, and the cells of the other face then read each piece with its carrier floor, so a strip narrower than a piece's bulge is cut until it decides or refuses typed (`CellBudget::RunCuts`), not read as a run of zero.

Found by `embed/near-run`. **This row belongs on `work/embedsmooth/`**
(the track that owns spline faces, cut on main on 2026-11-30; the
unit's base does not hold that directory yet): move it there when main
reaches this branch.

The near run (`geom_brep::Strangers::near_from_edge`,
`crates/geom-brep/src/extent.rs`) reads each piece of an edge as its
chord fattened by its bulge, the piece's cover's far distance from the
chord's line (`Chord::curved`). An arc of a circle is also read about
the whole circle, exactly. An ellipse, a spiric oval and a spline are
not, so their pieces under-read by the bulge:
- an ellipse's arc in 32 pieces: within a percent on a metre scale
  (`extent::tests::the_near_run_is_from_below_and_within_its_stated_under_read`:
  a true metre, read within `1e-2`);
- a spline piece's bulge is its control net's, which is fat, so how
  many pieces a spline is cut in decides whether a narrow strip beside
  it has a run at all.

**A piece count stands in for the bound, and a verdict rests on it**
(measured 2026-12-01 on the tour's spring, `projectbox/spring` and
`projectbox/cutaway_spring`, one body: a coil whose faces are strips
0.05 wide between two spline edges):
- at 32 pieces to a spline, 8 face-edge slots read a near run of ZERO.
  The pairs levered there cannot certify, the walk subdivides to its
  pair budget, and the body moved from `Embedded` (20 candidates, 4418
  discharged, 4398 splits) to `Refused Budget { Pairs 65536 }` on faces
  5 and 6 (41336 discharged, 65516 splits). The tour walk ran 721 s for
  397 s, nearly all of it those two stops;
- at 64 pieces the same 8 slots read 0.0032 to 0.028 (their far runs
  0.048 to 0.050), no slot reads zero, and the body is `Embedded`;
- at 16 pieces, as the shared edge or as the stranger, a long helical
  sweep refuses too
  (`a_long_helical_sweep_certifies_within_the_default_budget`).

So `SPLINE_HALVINGS` in `extent.rs` is 6 (64 pieces), and
`demos/tour/tests/projectbox.rs::the_spring_is_embedded_where_its_spline_strips_read_no_near_run`
is its guard. The count costs: the thread-invariance walk at `Sym`
(`mass_props_are_thread_count_invariant`) ran 114 s with splines at 64
and 81 s with every non-circle curve at 32, for 71 s without the near
run. How narrow a strip reads zero at 64 is not measured.

**What to do** (EMBED orchestrator's rulings on the unit's design note
and on 2026-12-01: file, do not tighten in that unit; P1 because a
tuning number now carries a verdict): read a spline piece through a
tighter cover than its net (a sub-net per piece, or a chord with a
second-difference bound), so that a narrow strip beside a spline edge
has a run at any count, and the count can fall.
