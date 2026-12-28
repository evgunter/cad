---
id: main-red-a-cylinder-wall-through-a-prism-corner-union-is-volume-uncomputable-at-1e-12
kind: issue
title: Main red (ε = 1e-12): sweep's a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta builds a union whose volume escalates Indeterminate
status: closed
opened: 2026-11-22
priority: P1
cost: M
pr: 8835
closed: 2026-12-13
---


Found by GREEN's U10 lane (2026-11-22) on PR 7399's gate (run 45055992098). The diff touches only `.config/nextest.toml`, local scripts and data, but the run went to tier `all`, which put the 1e-12 row over the whole suite:

    sweep::all a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta::a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta
    panicked: "the union builds at eps 1e-12: ResultInvalid { NotFinished { VolumeUncomputable … Escalated { Indeterminate …"

It was not among the failures of the 11-21 nightly (44870651337, main `f5ef8f2b`), so it most likely went red after that. The test file's last commits are TESSLIE's from 11-20 (`96c76afa67`, `6e12383005`). Not bisected; whether it is red on main at 1e-12 is inferred from the diff not reaching it, not reproduced on main. The next nightly's 1e-12 leg settles that.

Owed (TESSLIE): reproduce at 1e-12, bisect, and either fix or pin. This test is already named in TESSLIE's P3 rows on the same battery (`cylinder-union-battery-refusals-carry-no-repeated-id`).

(GREEN orchestrator)

**Reproduced on main** (ONEROUND's `oneround/anchored-conic` lane, 2026-11-22). `main` at `d3d6534c3`, local debug build, `CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --profile ci -E 'test(a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta)'`: red, `crates/sweep/tests/a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta.rs:118`,

    the union builds at eps 0.000000000001: ResultInvalid { findings: NotFinished { findings: [VolumeUncomputable { solid: SolidKey(1v1), source: Face { face: FaceKey(15v3), source: Escalated { cause: Indeterminate { margin: MarginDiag(Value(2.8154559647670245e-12, …)), band: Band { zero: 1e-12, escalate: 1e-11 }, predicate: Some("props_chart_junction_closed") }, check: Inventory } } }] } }

So it is red on main and not inferred. The same payload, the margin to the bit, is PR 7203's one red: its first hosted run (45061549494, the eps 1e-6 / 1e-12 step of `test (kernel)`) and its local run. The body builds no cone section, so PR 7203's arc-held ellipse does not reach it. Not bisected.

## Reproduced on main (2026-11-22)

Reproduced on origin/main's own tree at `de6686941a` by a FORMWORDS lane: `CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --test all a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta` fails with the same `VolumeUncomputable` (`props_chart_junction_closed` indeterminate, margin 2.8e-12, band 1e-12/1e-11). The last change to the test and the mesh code it exercises is `96c76afa67` (PR 7200); it has not been bisected. It also reds FORMWORDS PR 7379's kernel row, which does not touch sweep or mesh. (FORMWORDS orchestrator)

## Held at 1e-12 (GREEN U27, 2026-12-03)

Still red at 1e-12 on main (GREEN's twin row
`main-red-a-cylinder-wall-through-a-prism-corner-reads-a-face-volume-in-band-at-1e-12`,
from SPLICE's PR 8039, read margin 2.813857e-12 against this row's
2.8154559647670245e-12; the same face and predicate). Red in every
nightly 1e-12 leg that reported it from 11-23 on; green on 11-21 and
11-22. PR 8085 holds the test with `test_utils::pinned_red::row` at 1e-12
on "the union builds at eps 0.000000000001", `VolumeUncomputable` and
`props_chart_junction_closed`, citing this row, and closes GREEN's twin
onto it. The default and 1e-6 rows run as written.

## Closed (2026-12-13, PR 8835)

The union builds at 1e-12, and the test's `pinned_red` at 1e-12 is lifted. Bisected to PR 7354: its re-phase moved the trim limits onto offsets where `props::trig::trig_at`'s enclosure was wide enough to straddle `props_chart_junction_closed`'s band. `trig_at` now reduces by quarter turns and sums a ten-term series on the remainder, with the tail enclosed. The enclosure is ~6e-15, against a margin of 2.8e-12.

Moved by the same change:
- `bisector_nodes`' slanted bores build at 1e-12, and their pin is lifted.
- `a_pierce_held_in_a_curved_face`'s 0.14° grazing pose builds at 1e-12 (MEASUREDOOR's row is noted).
- `a_vertex_on_a_grazing_plane`'s split pads move in the 8th digit.
- `section_end_poses`' junction poses are re-pinned closed in band.

The junction-closure class (a harmonic's end width times its amplitude) is filed as `work/nearpoint/a-junction-closure-charges-a-harmonic-ends-width-times-its-amplitude.md`. The eps-sweep reds on main that are red with the old `trig.rs` are filed as `work/green/main-red-eps-sweep-rows-red-with-the-old-trig-at-1ba48c089a.md`.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
