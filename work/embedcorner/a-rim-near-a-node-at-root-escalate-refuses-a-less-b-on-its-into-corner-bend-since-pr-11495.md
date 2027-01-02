---
id: a-rim-near-a-node-at-root-escalate-refuses-a-less-b-on-its-into-corner-bend-since-pr-11495
kind: issue
title: A rim's vertex beyond the partner's cap, √escalate off a node, refuses A less B ResultInvalid on two in-band into-corner bends since PR 11495
status: open
opened: 2026-12-29
priority: P2
cost: M
---


## What

`sweep::all bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order` (`crates/sweep/tests/bisector_nodes.rs:549`, slow set) has been red at ε 1e-9 and at the least ε since EMBEDCORNER's PR 11495 (`2ff978d5abe`, "line-arc-tangent"). It passes at that merge's first parent, `8460d1c22c6` (GREEN lane B, round 14, run locally).

At the pose *the rim's vertex beyond the partner's cap*, `d = √escalate` off the node (1e-4 at 1e-9, 3.70e-6 at the least ε), five cells build and `A ∖ B` refuses:

```text
RimVertexBeyond, 100000 zeros off: every operation and order answers alike:
[Built, Built, Built, Built, Refused(ResultInvalid), Built]
```

Its refusal is `ResultInvalid { NotFinished }` with two findings from the tier-3 check that PR 11495 added (`into_corner_errors`, `crates/topo/src/tied_vertex.rs`): both are `EdgeIntoCornerUnparted` on edge `EdgeKey(19v3)`, at `VertexKey(11v1)` into `FaceKey(3v1)` and at `VertexKey(12v1)` into `FaceKey(6v1)`, each `InBand` on `topo::TiedVertexRead::IntoCornerBend`. Their margins are −0.5·escalate and −1.0·escalate at both ε (−5.0e-9 and −1.0e-8 at 1e-9). That matches the lune's sagitta at this pose, `d²/2 = escalate/2`, and twice it. So the check reads a real bend in band and refuses the finished body.

No wrong body leaves the boolean: the cell refuses. What is wrong is the kind of answer. The row owes this pose a build in every cell (`Owes::Alike`, and "past" the band every cell builds). One cell instead ends in `ResultInvalid`, which the row reads as a finish rejecting the boolean's own output, not as a refusal by margin.

Pinned at the default and least ε in `bisector_nodes.rs` on this row.

## What would close it

Either the into-corner check is not asked of this pose's edge (the rim's short arc beside the node, which the row says is minted at its walls' whole reach), or an in-band bend refuses by its margin in every cell alike, as the row's `Owes::InBand` reads it, and the row is told so. Then the pin comes off.

## Two seam splits, at the least ε (GREEN, lane B, round 15)

Two more rows of `sweep::all` turned red at the least ε with PR 11495 (each passes at `8460d1c22c6` and fails at `2ff978d5abe`, run locally). They fail the same way on main `0d25d9b5b3d`:

- `an_aimed_ray_from_far_reads_a_split_side_right::a_seam_split_a_hair_off_tangency_reads_no_side_inside_out` (`crates/sweep/tests/an_aimed_ray_from_far_reads_a_split_side_right.rs:191`), at `φ 0.404…, ψ 2e-7`: "a side refuses on the ellipse's own rounding alone".
- `split_seam_vanishing_tilt::a_split_through_a_seam_vertex_returns_no_side_tier_three_refuses` (`crates/sweep/tests/split_seam_vanishing_tilt.rs:247`), at `φ 2.2, ψ 1e-6`: "every finding is the ellipse's own rounding, ending with no lever".

Each split side's refusal still holds the `Pcurve` `ResidualExceeded` finding that both rows expect. It now also holds two findings from PR 11495's check: `EdgeIntoCornerUnparted { vertex: VertexKey(7v1), edge: EdgeKey(2v1), face: FaceKey(9v3), cause: Cross(FaceKey(4v1)) }` and `PinchCornerCrossed { face: FaceKey(4v1), vertex: VertexKey(7v1), edge: EdgeKey(2v1) }`. Unlike the rim's, these read a **decided** crossing, not an in-band bend. The rows say the side is refused for its ellipse's rounding alone, so either the check reads a crossing that is not there at a seam vertex a hair off tangency, or the rows' claim is wrong. A side that refuses still delivers no body. GREEN pins both at the least ε on this row.

## The seam-split census too, at the least ε (GREEN, lane A, round 19)

`an_aimed_ray_from_far_reads_a_split_side_right::the_seam_split_census_reads_no_side_inside_out`
stops at its first pose, `φ −3.1, ψ 1e-7, L 0, sign −1`, with the same three findings
as the hair-off row: "a side refuses on the ellipse's own rounding alone". It passes at
the merge before PR 11495 (`8ae55acdc27`) and fails at it (`2ff978d5abe`), debug at
opt-level 1, ε 1.37e-12, and on main `591c24ea531`. It is pinned at the least ε on this
row. At 1e-9 the census is red for another reason, held on
`work/green/main-red-the-seam-split-census-pins-eight-floor-stops-that-no-longer-stop.md`.

