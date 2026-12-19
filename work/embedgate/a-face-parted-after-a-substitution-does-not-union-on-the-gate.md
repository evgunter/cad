---
id: a-face-parted-after-a-substitution-does-not-union-on-the-gate
kind: issue
title: A brick unioned with a tile under its face and a keel parting that face does not build on the gate
status: open
opened: 2026-12-17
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
