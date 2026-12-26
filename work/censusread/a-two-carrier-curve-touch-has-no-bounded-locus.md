---
id: a-two-carrier-curve-touch-has-no-bounded-locus
kind: issue
title: A face-face record on two carriers is confirmed at one point of its tangent line: the touch's endpoints are not bounded by vertex records or the locus's closure (C3)
status: open
opened: 2026-10-11
cost: M
priority: P1
---


Found by CONTACTHOLD's fix pass on PR 4604 (dual review, R1 and R2).

`census::confirm_face_pair` (`crates/topo/src/census.rs`) reads a
face–face record on two carriers through `boolean::tangent_pair_at_rest`,
which derives the closed-form tangent line and meets the two faces'
extents along it (disjoint extents are stale). The census then places
the line in both faces (`boolean::rest_line_in_both_faces`) and, where it
runs through both, reads the C4 `Tangent` table over the overlap,
material sides included (`boolean::tangent_table_at_rest`). In both faces, the record is confirmed. Off either,
it is stale.

What C3 asks and this does not build: the touch's **endpoints**, the
places where the line leaves either face, "are bounded by vertex records
or the locus's closure; an unbacked bound is `UndeclaredContact`". The
midpoint read also judges a record stale whose line misses one face at
the middle but enters it elsewhere along the overlap. That's a false
refusal, never a false confirm. The fix is the curve-touch analogue of
`ef_overlap_cells`: cut the overlap where each face's boundary crosses
the line, read each cell's midpoint, and back each cell's two bounds the
way `ef_bound_backed` backs an edge-on-face overlap's.

## 2026-10-17 — parked on the D10 hold, moved from RESTREAD

RESTREAD read this row against the D10 hold (`docs/DESIGN.md`, State of
the build) and the open [ev] PR 4666 (the census records what it
decides): it stands on contact records, declared pairs or the shape of
at-rest findings, which INTENT stages 4 and 5 rebuild. Per RESTREAD's
plan (a row needing declared pairs or contact parks and moves to
CONTACTHOLD), it moved here by `git mv` with its id unchanged. Priced
`M` where it carried no cost. (RESTREAD orchestrator)

**Re-read 2026-10-29 (INTENT, D10 hold):** released. Stages 4 and 5 have rebuilt the records and the at-rest findings it stood on, and the midpoint read it describes is still the code (`census::confirm_face_pair`, `crates/topo/src/census.rs:9688`, through `rest_line_in_both_faces` and `tangent_table_at_rest`). Bounding the touch's ends does not depend on the declared-rung question (`a-glued-pair-is-re-read-through-the-declared-rung-which-bridges-in-band`) or on `the-at-rest-face-face-confirm-bridges-an-in-band-relative-curvature`, which own the `declared = true` posture.

Moved from `work/contacthold/` to `work/censusread/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live. Banded P3 M (it carried neither). Its midpoint false-stale half went with `a-tangent-locus-run-between-schedule-stations-is-read-through-no-face` (fixed by PR 6451); what is left is backing the touch's endpoints.

- 2026-12-24 — P1 from P3 (`reachhold/line-touch-end-confirm`): a boolean
  reaches it. Two unit discs kissing along a ruling, less a block that
  takes their tops off, finish at `Bar::Tier3Prime` with a face–face
  record that nothing bounds at the end the block cut. The poses, and the
  subtract's own half, are on
  `work/reachhold/a-subtract-through-a-line-touch-records-no-touch-at-the-end-it-cuts.md`.
  By hand: a boss whose flat cap is tangent to a disc's wall, handed the
  face–face record and the record of one of its two ends, finishes
  (`sweep/tests/a_touch_beside_its_face_record_is_confirmed_on_the_line.rs`,
  whose rows would then need the other end's record too).
- 2026-12-24 — the subtract and the intersection write that record now
  (`reachhold/subtract-cuts-a-line-touch`). So does a split that merges
  a seam away (`reachhold/split-keeps-a-merged-seams-touch`). No pose is
  known in which a boolean or a split leaves such an end unrecorded.

## Read 2026-12-26 (nothing run)

Does anything at the gate ask for the touch's ends yet? No.
`confirm_face_pair` (`crates/topo/src/census.rs`) goes from
`rest_line_in_both_faces` to `tangent_table_at_rest` and returns on
`TangentVerdict::Touch`. It is not handed the body's records (no `Declared`
and no `beside`, which `confirm_edge_face` does get), so it could not look
for an end's record as it stands.

- The midpoint read of the first section is gone: the line is read through
  both faces station by station (`line_through_both_faces`).
- `RestLineInBothFaces` keeps the overlap of the two faces' extents, and not
  the runs the line has inside both, so the ends to back are not in hand
  either.
  They are found and dropped: `line_runs_through_faces`
  (`line_runs.rs`) returns them, and `line_through_both_faces` keeps only
  whether one is interior.

Next step: keep those runs (its `all` flag is passed `false` there today),
and pass the records in, before an end can be asked for its backing as `ef_bound_backed`
asks for an edge's.
