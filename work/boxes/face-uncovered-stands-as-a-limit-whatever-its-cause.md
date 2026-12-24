---
id: face-uncovered-stands-as-a-limit-whatever-its-cause
kind: issue
title: ChartRegionError::FaceUncovered stands as a limit whatever its cause, where EdgeUncovered stands by its cause
status: closed
opened: 2026-11-15
priority: P3
cost: E
closed: 2026-12-24
---


`ChartRegionError::refusal` (`crates/topo/src/chart_region.rs`, the `FaceUncovered(_) => Ok(Refusal::Limit)` arm near :435) gives a face with no cover row 2, a limit, whatever caused it. A face cover refuses for an unbounded carrier (row 2) and also for a poisoned net, a non-finite datum or a boundary edge with no cover (stored-data faults, row 4). `crate::cover::EdgeUncovered::refusal` (`crates/topo/src/cover.rs`, PR 6976) derives an edge's standing from its cause: a limit only where every unknown is an unbounded locus, an abort otherwise, and an abort for a mixed refusal until it is split. `FaceUncovered` should stand the same way, read from its carrier refusal and its `BoundaryUnknown` entries, in one place beside the edge's.

## A second reader stands it as a limit (2026-11-20, `oneround/box-region`)

The session box now reads every face's cover (`topo::session_box`), and a face with none refuses as `ValidationError::SessionBoxUncovered`, a limit, whatever `FaceUncovered` holds. Measured across the workspace's fast set at ε = 1e-9, 1e-6 and 1e-12 and its slow set at 1e-9, every finished-body ask that met such a face met a stored-data fault: a placeholder or seed NURBS net (`geometric_cube::without_the_top_cap_tier3_rejects_the_nurbs_seed`, `review_m3_pr4::a_placeholder_nurbs_wall_is_refused_at_rest`, `verbs_cylsph_opening::the_join_dispatchs_refusal_says_what_it_actually_wires`), a net carrying poison (`tier3_tests::a_described_net_carrying_poison_is_named_by_the_surface_check`), or a torus datum describing no locus (`tier3_tests::check_1_names_the_analytic_datum_that_describes_no_locus`). Those bodies are the classes of cause that reach the gate.

## The session box now reads the cause (2026-11-22, `oneround/box-region`)

The gate and tier 3′ refuse a face with no cover first and alone. `ValidationError::SessionBoxUncovered` carries the `FaceUncovered`, and its sentence and recourse are its cause's (`uncovered_face`, `crates/topo/src/validate.rs:3357`):
- a net that bounds no region takes the placeholder's recourse;
- a non-finite datum, a boundary edge or vertex fault, or no loop that bounds the face takes the defect ending;
- an edge not built yet (scaffolding, an unbounded edge carrier) takes the not-yet ending.

That is a second reading of standing by cause, next to `EdgeUncovered::refusal`. When `FaceUncovered` gains its own standing, `uncovered_face` and `ChartRegionError::refusal` should both read it. A placeholder net and a poisoned one cannot yet be told apart: `work/lever/a-face-covers-refusal-names-no-placeholder-net.md`.

## Closed (2026-12-24, `boxes/cover-leftovers`)

`FaceUncovered::refusal` (`crates/topo/src/cover.rs`) states the standing by
cause: an abort for a face with no surface yet, a net or a datum that is not
finite, and any boundary entity that is a stored-data fault; a limit where
every boundary entity left unread is a reading not built.
`ChartRegionError::refusal` reads it. A face with no outline is a limit to a
ladder (`live::LONE_LOOP_REFUSAL`) and a defect at rest, which
`FaceUncovered::at_rest` states, and both of `validate.rs`'s at-rest readers
(`SessionBoxUncovered`, and the chart region's finding) stand and end by it.

- **What moved.** The chart region's refusal over a data fault was a limit
  and is an abort. At rest, the session box over a boundary that mixes a
  reading not built with a fault stood by whichever came first: it aborts,
  and its sentence names the fault. At rest, the chart region over an edge
  not built ended as a defect, where the session box ended "not yet" for the
  same refusal: it ends "not yet".
- **No verdict of a body moved.** No ladder reads a chart region's standing
  apart from a margin's today (`census::chart_region_finding` and
  `ray_walk::ending_of` treat a limit and an abort alike).
- `validate.rs`'s `uncovered_face`, named above, is now
  `UncoveredCause::words` and `uncovered_ending`.
