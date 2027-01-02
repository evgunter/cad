---
id: a-line-against-a-cone-forms-its-quadratic-from-the-apex
kind: issue
title: a line against a cone forms its quadratic from the apex, which a narrow cone puts far from the run
status: closed
opened: 2026-12-12
closed: 2027-01-02
priority: P0
cost: H
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/line-against-a-cone
---


Filed by the ONEROUND orchestrator, 2026-12-12, from the `line-foot` lane's final report on PR 9015 (its finding and figures; the review of that PR is asked to reproduce them).

## The finding

`geom_brep::curve_face::line_quadric`'s line × cone quadratic (`line_cone_quadratic`) is formed from `w = p − apex`: `C = (w·â)² − |w|² cos²α`, at `|w|²`. A narrow cone puts its apex `ρ/tan α` from the run the caller reads, so no datum on the line makes that form well conditioned, and the cone is the one quadric of PR 9015 that keeps main's rounding charge (`ConeCharge`: the depth's charge, the graze's bound, the root meter `line_quadric_cone_root_slack` with its windows, and the ray's cone slack in `topo::solid_contain`'s `RayHit::pair_as`).

Under Ev's answer on PR 8299 a charge goes with its formula's re-posing. The re-posing owed: read the cone about a point of its own beside the run, not about the apex.

## The pose that breaks the uncharged form

With the cone's charge deleted and the apex form kept, `sweep::revolve` of the profile (1,0), (1.0000001,1), (1,1) about y through `Partial(0.3)`, a cone wedge of half-angle 1e-7 with its apex about 1e7 m away, refuses `NotFinished{NegativeVolume}` on a body the base builds; `tools/tess-meter`'s `r1_mesh5_reach` holds it. On the lane's battery the uncharged apex form placed 368 of the 418 cone readings the base refuses, none wrong there.

## What a unit here does

Re-poses the cone's quadratic, deletes `ConeCharge` and the cone slack, counts what moves on the lane's battery (`analysis/oneround/line-foot/battery` on the PR's branch) with narrow cones added, and reports a class of valid bodies that newly refuses before it lands.

**Order, 2026-12-24 (orchestrator).** Parked on the cone's storage. A point of the cone's own beside the run, computed from a stored apex 1e7 m away, rounds at the apex's scale, so this re-posing is only as good as what is stored. A cone stored at the piece has that point.

**Order, 2027-01-02 (orchestrator): it no longer waits for the cone's storage.** The lane of `oneround/cone-rulings-beside-the-region` measured a cone from a circle beside the region, read from today's stored apex. With the apex inside the rounding reach (2,533 km at 1e-9, 5 km at 2e-12), 2,520 near-touching rods and cones gave no wrong answer. Past the reach two were wrong, and there the reader refuses by the stored extent's question. The same holds for a line, so the point beside the run is good wherever the apex is inside the reach.

**P0**, since bodies meet it. Of 72 subtracts of a rod from a tapered boss on main at 1e-9, 8 refuse `CurvedPierceUnsupported` by `LineQuadricRead::ConeRootSlack`, all with the rod's side 1 cm inside the boss's wall at drafts of 0.2° and 0.1°. Of 75 lines across cones of 1° of draft or less, 13 refuse at 1e-9 and all 75 at 2e-12.

## Closed

The quadratic is formed about the point of the line beside the run where its
vertex stands, held to the run, so the apex enters as one difference. Each of
two roots is read again at its own place. The depth is how deep the vertex
stands in the cone, `disc/(|A|·f)`, `f` the form's factor over the distance.
`ConeCharge`, the graze's own bound, the root meter with its windows and the
ray's cone slack are deleted, and nothing stands in for them.

**Past the reach** both readers, an edge's and a ray's, refuse with a limit of the
kernel (`implicit::apex_within_reach`). The refusal is asked of the run's nearest
point to the apex, at the rounding reach of the run's tolerance.

**Counted** on 19,584 lines at three ε, read by an edge and a ray, and judged at
70 digits. Inside the reach the form it replaces had 75, 57 and 43 wrong readings
at 1e-6, 1e-9 and 1.37e-12, and this one has none.

**Not covered:** a line whose own stored origin is thousands of kilometres from its
run. That origin is asked at the body's door, as every carrier's is.
