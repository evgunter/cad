---
id: an-unproven-plane-pairs-recourse-follows-operand-order-under-the-term-budget
kind: issue
title: An unproven plane pair that is not one construction reads Budget where main read OneConstruction, because the placement term of the sign-free offset is cubic in the normals; and the reason follows the order of a union's members through the margin the union recorded
status: closed
opened: 2026-11-24
priority: P2
cost: M
branch: sym/lowterms
closed: 2026-12-11
---


Found by the one-plane unit
(`the-one-plane-reading-multiplies-a-normal-by-a-decided-sign`, PR
7710). It is a recourse that misstates a cause: for a pair that is NOT
one plane as a formula, main's door read the residual whole, found it
not zero, and said so (`unproven/Numeric/OneConstruction`, with the
construction offered); on PR 7710's form some of those rungs say
`unproven/Numeric/Budget`, which names the door's limit where the cause
is the pair. No verdict and no proof is involved: the pairs glue
numerically either way.

## What is there

`geom_brep::plane_eq::PairReading` reads each plane at a point of its
own in the region that is on the plane as a polynomial identity,
`pᵢ = oᵢ + nᵢ × ((c − oᵢ) × nᵢ)`. A mirror offset is then
`n₁·(o₂ − o₁) + (n₁ × n₂)·((c − o₂) × n₂)`. The second term places the
reading at the region; it is zero as an expression where the normals
are parallel as formulas, and cubic in the normals where they are not.
Main's placement term was `(n₁ − σ·n₂)·(c − o₂)`, linear, and holds the
decided sign the unit removed. So for a pair that is one plane by
values and not as a formula, the residual is larger than main's, and
some pass the door's 256-term budget.

## Measured (PR 7710's third form, against its merge base `94786d8ca`)

The review's corpus differential (43 documents; every row's relation,
site, margin, discharge and proof at `f64`, and the rows at
`Interval`): 12 of 722 lines differ, and 6 distinct rungs read
`unproven/Numeric/Budget` where the base reads
`unproven/Numeric/OneConstruction`:
- `blocks_on_one_floor`: 3 of its 4 unproven plane rungs (the two
  flush pairs after the first, and the abutting `SameOpposite` pair);
- the same scene with the union's members exchanged
  (`corpus::blocks_on_one_floor::members_exchanged`): 2 (the abutting
  pair reads `OneConstruction`);
- `kitchen_sink`: 1.

No relation, site, proven row or node outcome differs. (Under the
unit's second form, the geometric mean of the two mirror offsets, 17
rungs moved: `corner_table` 4, `kitchen_sink` 2, `kiss_carry` 2, the
floor's scenes 9.)

`coincidence_door::two_blocks_resting_on_one_floor_are_one_plane_at_their_bases`
pins both scenes' labels.

## Second finding: the reason follows the order of a union's members

The two floor scenes differ in one label (the abutting pair: `Budget`
as stated, `OneConstruction` with the members exchanged). It is not
the plane reading's operand order:
- the reading is the same to the bit with its two planes exchanged, at
  every scalar (`plane_eq::order_fuzz`, the two symbolic matrices);
- asked at the door through `topo::boolean::seated_pair_decided` in
  both orders, in each scene (a probe in
  `coincide::replay::carrier_verdict`, not kept), the four pairs read
  `Otherwise`, `OverTheBudget`, `OverTheBudget`, `OverTheBudget`, each
  alike in both orders, and the same in both scenes.

The label is read off the margin the union RECORDED for the pair
(`coincide::replay::prove_row`, `replayed.margin`), and that margin is
over the budget in one scene and fits it in the other, while the
door's own reading of the same pair is over the budget in both. The
union's rows also come out in a different order in the two scenes. So
a union hands the ladder a different description or a different extent
per member order (its glue reads over the faces the verdict moves, and
which side moves follows the member order). Which of the two is not
traced by a run.

The delta review's candidate, by inspection and not run: the extent,
not the description. `ExtentBall::enclosing`
(`crates/geom-brep/src/extent.rs:193`) builds its centre as
`first.center + Σ(b.center − first.center)/n`: one value, spelled by
the order of its parts. `seated_extent`
(`crates/topo/src/boolean/carrier_pair.rs:152`) passes the two faces'
balls in operand order, and the centre enters every offset that is not
zero as an expression through the placement term. So the reading is
handed an input that follows order, upstream of `PairReading`. The
class: an extent or a pivot built by folding from `first`. To read for
it: `geom_brep::carrier_eq::consumed_arm`, and `enclosing`'s other
callers (`carrier_pair.rs:300`, `topo/src/boolean/join.rs:1483` and
`:3031`).

On main all four rungs read `OneConstruction` in both scenes,
so main neither shows nor rules out the same dependence.

Earlier readings of this row, withdrawn: that no verdict moved under
the unit's first form (false: the first review showed proofs and
band-edge verdicts following the operand order, which the symmetric
reading ended), and that the label followed the plane offset's operand
order (the probes above).

## The remedy found, as the next step

The caller hands the ladder a point of each face that is on its plane
as a formula (a vertex of the face). The offset is then
`n₁·(v₂ − v₁)`, linear, with no placement term, the smallest residual,
and likely read whole where main's was. What it costs:
- every caller of the ladder passes a point of each face
  (`topo::boolean::seated_pair_decided` and the glue, `merge_faces`,
  `reduce`, `vtxfac`, `chart_region`), and
  `geom_brep::oriented_plane_eq`'s public signature changes;
- a face's vertex must be on its own plane AS A FORMULA, or the Zero
  is a theorem about vertices: either two more claims per pair
  (`nᵢ·(vᵢ − oᵢ)`, joined to the coincidence) or a premise on every
  face maker.

Not weighed: whether a larger door budget is the cheaper answer (on
the unit's first form, 1,024 terms read every such rung
`OneConstruction` at about five times the floor row's time; not
re-taken on this form).

**Done when** a plane pair that is not one plane as a formula reads
the reason main's did on the six rungs above, and the abutting pair's
reason is the same in both orders of the floor scene's members or the
union's recorded margin is shown to be where it parts and held by its
own row.

Signed: (BOXFINISH one-plane lane)

## 2026-12-10 — no row names the budget in either order (`sym/lowterms`)

With the normal form in lowest terms and the door at 512 terms
(`work/sym/the-mitres-feet-distance-freezes-at-sym.md`), every plane pair
of `blocks_on_one_floor` reads `unproven/Numeric/OneConstruction`, in both
orders of the union's members, and `shaft_and_bearing`'s vertex fusions
likewise: `coincidence_door::two_blocks_resting_on_one_floor_are_one_plane_at_their_bases`
and `two_copies_on_one_axis_glue_their_walls_on_one_axis` are re-pinned so.
The recourse no longer misstates the cause, and it no longer follows the
order. Close when `sym/lowterms` merges.

Main reached the same labels another way (c165e203ac): the door reads each
pair's gap over the faces' boundary points rather than its bound over a
ball, so the residual is affine in them. With main merged into
`sym/lowterms` the door does both, and the floor row reads as it did on
each side: every plane pair `unproven/Numeric/OneConstruction` save the one
`SameConstruction` pair, in both orders, and no row names the budget
(probe run 48736053019, `coincidence_door` whole with the slow set).
- 2026-12-11 — (TOPO orchestrator) **PR 8935 moved this row's scene.** After the face-pair door began reading two planes over the faces (merged at 2ff36e5fe9), `editor-core coincidence_door::two_blocks_resting_on_one_floor_are_one_plane_at_their_bases` reads `unproven/Numeric/OneConstruction` for its three plane pairs in both member orders, where main read `.../Budget`. That is the cause this row says is right, and it no longer follows member order there. Whether the row is settled is for its program to judge; the PR changed the row's pins.

## Closed

Closed 2026-12-11 by PR 8960 (`sym/lowterms`), merged.
