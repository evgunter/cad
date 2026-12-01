---
id: a-curved-edge-that-is-no-circle-is-read-through-its-pieces-bulge-so-a-strip-narrower-than-it-has-no-near-run
kind: issue
title: An ellipse, spiric or spline edge is read through its pieces' bulge, a spline's through its net: a strip narrower than the bulge reads a near run of zero and its pair cannot certify
status: open
opened: 2026-11-30
priority: P2
cost: M
---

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
- a spline piece's bulge is its control net's, which is fat. Measured on
  the unit's first probe: a strip 0.035 wide between two spline edges
  reads a near run of ZERO (8 face-edge slots in the tour's walk, one
  spring-like body; none in the suite file's rows, whose other zeros
  are edges of one face that cross, in rows that pin a violated body).

A near run of zero only refuses: the pair cannot be certified by
`injective::parts` at any angle. No verdict moved on those bodies when
it was measured, because their pairs are discharged without `parts`
there.

**What to do** (EMBED orchestrator's ruling on the unit's design note:
file, do not tighten in that unit): read a spline piece through a
tighter cover than its net (a sub-net per piece, or a chord with a
second-difference bound), so that a narrow strip beside a spline edge
has a run.
