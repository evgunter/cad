---
id: a-face-parted-after-a-substitution-does-not-union-on-the-gate
kind: issue
title: A brick unioned with a tile under its face and a keel parting that face does not build on the gate
status: closed
opened: 2026-12-17
closed: 2026-12-23
priority: P2
cost: E
---

## Finding

CI's `test (kernel)` job on PR 9553 (run 50141295039, job 154615775132, head `dd8728c2c3`, default ε, `--profile ci`) reds
`topo boolean::holdings_rows::a_face_parted_after_a_substitution_holds_the_tile_only_where_it_lies`
(`crates/topo/src/boolean/holdings_rows.rs:373`, "mirror false: the union
builds"). The test drops the error, so the refusal is not known. No row
names this test. The same red appears in a local topo run on PR 9542's
branch merged with the gate (2026-12-17).

The body is a keel whose tip lies in the brick's face `y = 1` from edge to
edge. That is the keel-in-a-face shape
`work/embedgate/a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate.md`
reads at the at-rest gate, so that gate is the likely refuser. Not traced.

## Fix

Print the refusal at `:373`, then attach the test to the row that owns
it, or keep this row.

## Closed

The refuser was the gate's tie reading, `SelfContactUnread { EdgeFaceEndUnrecorded }`,
on a valid body. The keel's edge lies in the parted face from rim to rim. Each
of its ends rests inside an **edge** of that rim, and the op records it there (a
vertex–edge record at each end, beside the edge–face record).
`census::ties::slit_ends` read an end at a corner of the rim, inside the face, or
at a rim corner inside the edge, and not that one. It reads it now, and the test
passes in both mirrors.

An end named on the rim need not be where the edge enters the face, so the two
named ends are also held to the bounds of the one stretch the edge lies in the
face over (`census::ties::one_overlap`;
`record_ties::a_slits_end_is_where_its_edge_enters_the_face`).

The records can name more than two points of the edge on the face's rim, since the
edge can touch the rim where it does not enter the face. They are candidates, and
each bound of the stretch takes the one that lies there
(`record_ties::a_slit_starts_where_its_edge_enters_not_where_it_first_touches_the_rim`).
