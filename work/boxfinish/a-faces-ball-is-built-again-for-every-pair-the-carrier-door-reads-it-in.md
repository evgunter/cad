---
id: a-faces-ball-is-built-again-for-every-pair-the-carrier-door-reads-it-in
kind: issue
title: A face's ball is built again for every pair the carrier door reads it in
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Measured by the lane of PRs 10096, 10154 and 10306, looking for what the
at-rest exception's deletion costs.

`boolean::carrier_pair::seated_extent` reads the ball that encloses two
faces, and builds both faces' covers and balls from nothing each time
(`seated_ball`, `face_ball`). Its callers walk pairs of neighbours, so a
face's ball is built once for every such pair it is in. None of them holds
one: the merge holds face records alone, and the census asks through
`carrier_pair_decided` pair by pair.

Its share of samples with the exception deleted and the reach reading its
far end alone (about 245 samples each, 95% interval), 2026-12-24:

| drive | share | who asks |
|---|---|---|
| `heat_sink#v7` | 22% ± 5 | `merge_faces::unmerged_pairs` 28 of 54, `merge_coplanar_faces` 17, the census 9 |
| `kitchen_sink#v4` | 7% ± 3 | mostly the census (13 of 17) |
| `die_composed#v18` | 3% ± 2 | `unmerged_pairs`, all 8 |

That is not what a cure would save: each face's first ball stays.

## To count before anything is built

1. How often a face repeats, and how often a pair does, by caller. Two
   faces that share several edges are asked about once per edge, and asking
   each pair once is a smaller change than holding anything.
2. How many pairs are settled before any ball by what the caller already
   has: the two kinds, or two normals clear of each other.
3. The time in first balls against repeated ones.

## If a holder is still the answer

It borrows the body and lives for one pass, so no cache stands on `Body`
and the merge's pass ends before the merge edits. `face_cover` can record
decisions (a lift's turn), so each ball is kept with its record and goes
through `k_stats::replay_or_derive`: a kept ball and a derived one leave
the same record.
