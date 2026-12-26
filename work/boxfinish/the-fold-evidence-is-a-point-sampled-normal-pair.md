---
id: the-fold-evidence-is-a-point-sampled-normal-pair
kind: issue
title: The fold evidence is a point-sampled normal pair, so an honest wall to an apex spends its budget and reads Spent
status: closed
opened: 2026-12-21
priority: P2
cost: H
refs: [a-spline-wall-with-a-collapsed-side-reads-no-lever-so-check-6-exempts-it, a-fold-the-tiles-do-not-resolve-reads-a-side, 9698]
closed: 2026-12-24
---

Filed by BOXFINISH's `boxfinish/collapsed-side-lever` (PR 9698), third
fix pass, item 3. Nothing `main` read is lost: `main` read these walls
`NoLever`. Check 6 refuses nothing because of it.

## What

`topo::spline_trim::Tiling::folds` reads a fold off two tiles that share
a stretch of edge, one of them reading no positive element, whose
normals at their middles point against each other. The test is:
- one point-sampled normal per tile (`middle_normal`, the value channel
  of `S_u × S_v` at the tile's middle);
- compared with a raw `< 0.0`, with no band.

While such a pair stands, short of the last rung no side is read
(`Tiling::unresolved`), and the pair's tiles are quartered first. A
tile on a collapsed side reads no element at any depth. So where an
honest wall's normals at an apex stand more than a right angle apart
across a crease or a sharp rim, the pair never resolves: the quartering
runs to `TILE_READS` and the wall reads `Spent`.

`Fold` versus `Spent` is decided by whether the budget ran out first. So
no fixture measured reads `Fold` by name, and `Fold` is in effect
reachable only on charts small enough to reach the last rung's depth
within the budget.

Fixtures (both `#[ignore]`d on this row):
- `spline_trim_review_rows.rs`' `a_sharp_crease_into_a_collapsed_side_is_not_read_as_a_fold`:
  a tent creased into a collapsed side, wings 99° to 164° apart.
- `spline_trim_area_rows.rs`' `a_wall_to_an_apex_from_a_sharply_turning_rim_reads_its_side`:
  a cone from an apex over a rim whose middle control point is 20 to
  200 out.

Both read `Spent` at every ε.

## Cost (PR 9698's third fix pass)

Every collapsed-side wall now runs its quartering to the budget's end,
since its apex tiles are unresolved at every depth:
- the former-`NoLever` median on one slice went from 65 µs to 3.2 ms
  (max 42 ms);
- step-import's total went from 10.5 to 627 ms over 716 reads;
- a one-cell triangle wall went from 0.8 to 13 ms.
- a 12-gon pyramid on `u ∈ [3.25, 3.75]` (period 0.5), with its floor on
  the apex and its roof a period on, reads `Undecided` both ways. On
  `[0, 1]`, `[0, 2.5]`, `[−1.3, 0.7]` and `[1e6, 1e6 + 1]` it reads its
  side; `main` reads `NoLever`. The cause is the budget at an apex 1.7
  periods long (one of PR 9698's last confirming reviews).

## What would close it

- **A signed reading of the element over a tile:** the sign of
  `(S_u × S_v)·d` from the Bernstein form of the cross product's net.
  This shares its means with `a-fold-the-tiles-do-not-resolve-reads-a-side`.
  A tile whose signed element is one-signed holds no fold, whatever its
  magnitude does at an apex. That also gives the cheaper stopping rule:
  a collapsed-side tile shown one-signed is resolved and is not
  quartered again.
- **The test's band:** a band on the normals' dot product, so a pair
  nearly at right angles is not read either way.

## Closed (2026-12-24)

`Tiling::folds` and its sampled normals are gone with the tiles
(`a-fold-the-tiles-do-not-resolve-reads-a-side` says what is read instead).
Both fixtures read their side, at every ε the rows run at: the tent creased
into its apex and the cone over a sharply turning rim are cases of
`spline_trim::side::side_rows::a_wall_with_a_collapsed_side_reads_its_side`,
and no budget is spent at an apex.
