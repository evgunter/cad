---
id: tail-turbines-edge-170-refuses-at-its-end-foot-since-the-foot-reads-its-distance
kind: issue
title: step-import: TAIL_TURBINE's edge #170 refuses at its end's foot since spline_end_param reads the foot's distance (PR 9446), ahead of #217's marched-loop refusal
status: closed
opened: 2026-12-19
priority: P2
cost: M
closed: 2026-12-23
pr: 10265
branch: importgate/curved-rings
---


Found by GREEN's lane A (`green/tail-turbine-and-washer`, PR 9611), on the nightly
of 2026-12-19 (run 50448586029, main `819bd42a26`).

## Measured

`tests/fixtures/wild/stepcode/TAIL_TURBINE.stp` refuses at every band
(1e-9, 1e-6, 1e-12) with "step import: entity #170: a built spline
carrier whose end does not project onto it". That is
`spline_end_param`'s refusal (`crates/step-import/src/build.rs:1467`)
when `geom_brep::stopped_foot::foot_on` reads no foot on the point at
the file's band (`build.rs:1463`).

Bisected on hosted probes to ONEROUND's PR 9446 (`oneround/loop-stops`,
merge `09d0cba289`): on its first parent `4e37c73435` the file refuses as
`tests/tier_gate.rs` recorded (edge `#217`'s ends at the default and fine
bands, `#170`'s certificate at 1e-6), on the merge as above (probes
50519905460, 50519907370, 50519909370, 50519911109). PR 9446's item 6
says why the site moved: the settled arm returned the projection's `t`
without reading its distance, and now an end whose point stands off its
carrier "is no longer cut at a stationary point of the distance".

The disposition is unchanged (the file refused before and refuses now),
but the reason moved off the edge the open IMPORTGATE row is about
(`work/importgate/a-marched-section-edge-across-its-loops-start-refuses-at-import.md`,
which measured `#170` running from 0.027 to 0.766 on the marched loop),
so that row's reading is masked while this one stands.

GREEN pinned the reading in `tests/tier_gate.rs`'s three TAIL_TURBINE
cells (`TAIL_TURBINE_END_FOOT_OFF`); `tests/wild.rs` reads those cells.

## The question

Does `#170`'s end really stand off the built marched loop by more than
the file's band (so item 6 is right and the refusal is the file's), or
does the run stop short of a foot that is on the point (a projector
regression on a closed spline)? If the first, re-word the IMPORTGATE
row's reading and keep the pin with that reason; if the second, fix the
run and the cells go back to `#217`'s reading.

Reproduce:

    CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p step-import \
      -E 'test(=tier_gate::every_corpus_import_passes_the_shared_gate) | test(=wild::wild_refusals_are_typed_and_name_their_class)'

(the pinned cells pass; the reading is "entity #170: …" at every ε)

## Closed

The second: the run stopped short of a foot that is on the point.
`spline_end_param` seeded the projection at the loop's own start, and from
there the run stops against the clamped end. The end is projected from no
seed (`geom::NurbsCurve3::project`), on the loop opened off the edge, and the
file imports at every ε the suite pins.
