---
id: a-seamless-band-mints-and-passes-tier-3-though-loopwraps-says-no-constructor-makes-one
kind: issue
title: ring_path's parity on a cone or torus assumes that no loop of the face winds the axis, and a seamless cone band built through the Euler doors passes tier 3
status: open
priority: P3
cost: M
opened: 2026-10-12
---



## What

`crates/topo/tests/a_seamless_pipe_cut_by_an_oblique_plane_measures.rs`
(FLUX, `flux/cylinder-band-quad`) builds a seamless pipe through public
Euler doors alone (`mvfs`, `set_face_surface`, `mef`, `mev_line`,
`kemr`, `set_face_surfaces_describing`, `set_edge_curve`): one
cylinder face whose two loops each wind the cylinder once. Measured:
`topo::mint_pcurves` succeeds, `validate_closed` and
`validate_geometric` are `Ok(())`, and `mass_properties` measures it.

Two pieces of text say this body cannot exist:

- `topo::pcurves::PcurveMintError::LoopWraps`' Display
  (`crates/topo/src/pcurves.rs`, the `Self::LoopWraps` arm): "no
  constructor is known to produce this, so report the body that
  reached it". `chart_boundary` returns it on a seamless band
  (`boolean::section_cert_rows`'
  `w2_refuses_a_seamless_band_and_clears_a_banded_wall` pins it), and
  the public doors above produce one. (`validate.rs`' reading of the
  same variant already says "cannot yet map", the honest one.)
- `topo::ring_path`'s module docs argue the parity of a path is
  path-independent because "tier 3's pcurve mint refuses a face whose
  outer loop spans a full period or whose loop wraps
  (`PcurveMintError::{OuterSpansPeriod, LoopWraps}`), so a face that
  reaches round the axis is cut by its seam" — on a cone, and on a
  torus for a loop whose walk closes only by a period. On a cylinder
  the mint accepts the band (measured above). Unmeasured: whether a
  seamless cone frustum or torus band built the same way is also
  accepted. If it is, the premise the parity argument rests on is
  false for a body the public doors make.

## The shape of a fix

Measure the cone and torus cases first. Then either the mint refuses
a wrapped loop where `ring_path` needs it to (and the Display stays,
re-worded to name the doors that reach it), or `ring_path` decides
its premise rather than citing the mint.

## Re-read (2026-10-26, tracker sweep, main `bb25fa4f`)

The first bullet's text is gone: `PcurveMintError` has no `LoopWraps`
variant now (no `LoopWraps` anywhere in `crates/`). The second bullet
stands in a changed form: `topo::ring_path`'s module docs
(`crates/topo/src/ring_path.rs:41-55`) no longer cite the mint's
refusal. They now say "the at-rest pass does not yet refuse a loop that
winds", cite this row, and still rest the path-independence of a
crossing's parity on "no loop of the face winds". So the owed work is
the second half of "The shape of a fix": either a winding loop refuses
where `ring_path` needs it to, or `ring_path` decides its premise.

## Evidence (2026-10-31, SECT `sect/rehome-by-path`, PR 6047)

A cylinder face re-homes its rings by the parity of a path across the
run (`chord_join::path_ring_side`). That reads membership only where
the run bounds a disc of the face's chart: on a seamless band whose
run winds round the axis, which side is the new face's would be read
off the run's orientation, which the parity never sees
(`crate::ring_path`'s module docs). A constructor that makes such a
band needs that reading, or a typed refusal there, first.


- 2026-11-02 — moved from PCTAIL to PCERT by `git mv` when PCTAIL merged into PCERT, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and PCTAIL had fallen far under it).

## Evidence from TESSLANE's lift measurement (2026-11-14)

Pinned in `crates/mesh/tests/lift_probes.rs` (`a_loop_of_whole_turn_rims_ends_a_period_from_its_start`). The cone and torus cases this row calls unmeasured are run:

| band, through the Euler doors | `topo::finish` | closed / geometric / pcurves validators | `mesh::tessellate` |
|---|---|---|---|
| cylinder pipe, oblique roof | finishes | clean / clean / clean | `RingOnCurvedFace` |
| cone frustum | finishes | clean / clean / clean | `RingOnCurvedFace` |
| torus band (minor angle ∓π/4) | `VolumeUncomputable` | clean / refuses / clean | `RingOnCurvedFace` |

The torus payload is `NotIsoRectangle { what: "a torus face whose loops wind the torus (a seamless band): its chart Green form folds no winding loop" }`. Each band's outer loop and ring end one `u` period from their start (`closes_in_chart` false). No door-built pipe, cone, ball, washer or donut has such a loop. (TESSLANE orchestrator)

- 2026-12-05 (TESSLANE, from the weighing of `rectangle-faces-move-to-the-chart-lane`) — **neither mesh lane meshes a face whose outer loop winds its chart.** The chart lane refuses it at the lift's door (`DomainUnread { OuterOpen }`), and of 48 such face rows in the `mesh` suite the curved lane refuses 47 under its own names (`tesslane/rectangle-measure`, `measure/rectangle-lanes/data/mesh-suite.jsonl.gz`). Every body behind those rows is hand-built and invalid at rest; no finished seamless band was among them. `docs/DESIGN.md` `[topology]` ("a wall keeps the cuts its author wrote: the kernel adds none") keeps a seamless band valid, so if this row's answer is that the band stands, meshing it is a reach row of its own on `mesh`; unit 6 leaves it refused, in one place rather than two.

## Clean-up (2026-12-24)

Retitled: `LoopWraps` is gone. The cylinder and cone bands finish and
validate, and `ring_path`'s docs rest a cone's and a torus's parity on no
loop of the face winding round the axis, which such a cone band breaks.
