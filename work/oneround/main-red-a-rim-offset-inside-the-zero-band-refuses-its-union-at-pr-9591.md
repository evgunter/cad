---
id: main-red-a-rim-offset-inside-the-zero-band-refuses-its-union-at-pr-9591
kind: issue
title: Main red (slow set): a rim offset inside the zero band refuses its union on an arc–cylinder root since PR 9591
status: closed
opened: 2026-12-20
priority: P1
branch: oneround/main-reds
closed: 2026-12-22
---


## Finding

Found by BOXFINISH's nightly-1220 lane (`boxfinish/nightly-1220`),
triaging nightly run 50585610945 on `3cee88e99a`.

`sweep::all`
`pi_seam_and_kiss_through_the_boolean::a_rim_offset_inside_the_zero_band_answers_alike_in_both_member_orders`
(`crates/sweep/tests/pi_seam_and_kiss_through_the_boolean.rs`, the
union's `expect` near line 901) is red at the default ε and at 1e-12:
the union refuses on an arc–cylinder root its end-run decision cannot
settle, about 1.35 ε below zero.

```
k = 0.9, order 0: the union builds: Err(CurvedPierceEscalated { operand: B, face: FaceKey(3v1), edge: EdgeKey(1v1), decision: ArcCylinderRoots, diag: Indeterminate { margin: MarginDiag(Value(-1.3500001116995008e-9, None, ZeroWord(0))), terminal_sliver: false, band: Band { zero: 1e-9, ... }, predicate: Some("curve_face_end_run_at") } })
```

A separate cause from
`main-red-three-torus-ring-rows-move-their-winding-count-at-pr-9591.md`
as far as the panics read (one is a K count, this is a refusal), filed
apart so each can close on its own.

## The merge

**PR 9591 (`oneround/conic-distance-walk`, merge `ab8d774cae`).**
Hosted `probe.yml`, default ε, slow set: green at `e1534e48d7` (run
50624727129; only a `[skip ci]` render commit lies between it and the
merge's first parent), red at the merge (run 50624742142), and red at
every later merge probed and on main `984fda1259` (run 50615707091).

## Reproduce

```
cargo nextest run --profile ci -p sweep --ignore-default-filter \
  -E 'binary_id(sweep::all) & test(a_rim_offset_inside_the_zero_band_answers_alike_in_both_member_orders)'
```
