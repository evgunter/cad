# Trace then fix: main red since PR 8450 — three sweep embedding rows refuse plane against torus, turned (P0)

Row: `work/embedchart/main-red-three-embedding-rows-refuse-plane-against-torus-turned-since-the-square-run-reading.md` (filed by EMBED, 2026-12-06 18:34Z). Read it whole.
Discipline: `briefs/trace-then-fix-common.md` on this branch and `docs/prompts/implementer-discipline.md` on main.
Branch: `embedchart/plane-torus-turned` off current main.

## What is known

Three rows of `crates/sweep/tests/self_intersection_proves_injectivity.rs` are red on main (slow set: `--profile ci --ignore-default-filter`):
- `a_four_arc_barrel_holds_at_both_scalars_in_every_pose`
- `the_rounded_octagon_holds_at_both_scalars_in_every_pose`
- `a_support_face_c1_through_a_vertex_is_embedded_at_its_tangent_joints`

Each refuses `Uncertified { arm: Departure }`, plane against torus across an edge, turned and mirrored. As built they hold. Bisected to `f2a1206ec5`, the merge of PR 8450 (`embedchart/square-run-t`, our P0 run-turning-square reading: a run turning square at its vertex signed by a separator).

Since then:
- PR 8575 (`embedchart/square-run-poses`, merged 19:00Z) changed `PastVertex::places_line` (a line within the vertex's reading is placed by its face side) and `Psi::gradient_norm`'s graph arm. It may already move these rows.
- EMBED is building a torus carrier in `implicit_of` (`embed/torus-carrier`). Designer A's probe (`PROBE_TORUS` on `embedchart/design-interval-reflex-A`) may also move them. EMBED's lane was asked to read the three rows on its head.

## Step 1 — measure (report before any fix)

1. Run the three rows on current main, which includes 8575. Do they still fail, and with the same refusal and the same cells?
2. Run them on `f2a1206ec5^1` and on `f2a1206ec5`, and name what PR 8450 changed that these pairs now read.
3. Trace the barrel's turned pose to the refusing cell, from `1v1` against `18v1` across `32v1`. Which reading of 8450 refuses it, and is that reading pose-dependent where it should not be?
4. Run them under `PROBE_TORUS`, cherry-picked or rebuilt from designer A's probe, as evidence only.

Report via send_message to "@parent" after Step 1, with the root cause and a proposed fix.
- If the fix needs a concession, or narrows what 8450 certifies on the rows it fixed (`a_torus_wall_corner_against_its_cutting_plane`, the census door), stop and ask.
- If the torus carrier alone fixes them, say so: then the row may be parked on EMBED's row instead.

## Step 2 — fix, after the orchestrator's go

Use the usual trace-then-fix shape:
- add a pin row per cause;
- add mutants;
- give before/after numbers on the census door, the posed census and the tour walk;
- open a PR and do not merge.
