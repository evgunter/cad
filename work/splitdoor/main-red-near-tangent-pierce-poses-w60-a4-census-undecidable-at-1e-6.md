---
id: main-red-near-tangent-pierce-poses-w60-a4-census-undecidable-at-1e-6
kind: issue
title: Main red at ε 1e-6: near_tangent_pierce_poses' w60 nt e1 a4 d1e-7 prism ∪ cube fails tier 3′ CensusUndecidable
status: open
opened: 2026-11-01
priority: P1
cost: M
design: true
pr: 10082
branch: splitdoor/w60-a4-census-at-1e-6
---

Found by the TANGRIM inflection-ruling lane's outcome diff, on
`origin/main` e669a2f891 (the merge of PR 6217) and identically on its
branch, which touches no planar-pair path.

**The red.** `sweep::all near_tangent_pierce_poses::near_tangent_pierce_poses_build_their_closed_form_or_refuse_typed`
(slow set) fails at ε = 1e-6 (`near_tangent_pierce_poses.rs`, its
final `assert!`); it passes at the default ε. It reads "1 of the poses'
runs are wrong: w60 nt e1 a4 d1e-7, prism ∪ cube: fails tier 3′
definitely", with the one finding

```
CensusUndecidable { a: Solid(1v1), b: Solid(2v1),
  what: "another finding left their boundaries unchecked, and this one cannot be decided until that is resolved. Recourse: resolve that finding first",
  reason: MayOverlap }
```

This is not the closed
`work/restread/main-red-near-tangent-pierce-poses-pinned-finding-moved-at-1e-6.md`
(pose w345 a3.8, a pinned finding's numbers). Not bisected; the first
thing owed is the commit that turned it red, then which finding left
the boundaries unchecked.

Moved from `work/issues/` to `work/restread/` on 2026-11-03, when the `work/issues/` bucket was retired (Ev's direction, in chat); id and body unchanged.

## Dated and pinned (GREEN, 2026-11-14)

Still red on main `b363f5fa1` with the same finding. In the nightly it passed at ε 1e-6 on 11-01 (main `fbfebd92`) and has failed since 11-02 (main `8a440cfa`).

Bisected, first-parent, at ε 1e-6: green at `082c42d27`; red at `367ff259a`, the merge of PR 6212 (`splitdoor/prism-tilt-reach`, which changed `crates/topo/src/boolean/sectors.rs`, `insert.rs` and `vtxfac.rs`), whose first parent is `082c42d27`; red at `d05cc76c9`, `8a611050d`, `286c28f0a`, `e669a2f89` and `cda6d86c4`. So the boolean changed what it builds for this pose, and the census then cannot decide the body. Which finding leaves the boundaries unchecked is still owed, and whether the body PR 6212 builds here is right is SPLITDOOR's half of the question.

The row is under `test_utils::pinned_red::row` at ε 1e-6 on that message (`green/eps-1e-6`): the one wrong run, `w60 nt e1 a4 d1e-7, prism ∪ cube`, `CensusUndecidable`, `MayOverlap`. Take the pin off with the fix.

## Moved to SPLITDOOR and banded (GREEN, 2026-11-14, PR 6934's fix pass)

Moved from `work/restread/` by `git mv`, id and body unchanged: the merge that turned it red is SPLITDOOR's PR 6212, and the code it changed is the boolean's (`crates/topo/src/boolean/sectors.rs`, `insert.rs`, `vtxfac.rs`), not the census's.

Reproduce: `CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p sweep --test all -E 'test(=near_tangent_pierce_poses::near_tangent_pierce_poses_build_their_closed_form_or_refuse_typed)'` (about 20 s in debug; take the `pinned_red` wrapper off the test to see the finding).

Band: P1. The union returns a body and the census cannot decide it (`CensusUndecidable`, `MayOverlap`); nothing measured says the body is wrong, and the pose is a near-tangent pierce `1e-7` off at ε 1e-6, not everyday geometry. If the body is shown wrong (its volume against the pose's closed form, which the row's own check would read once tier 3′ passes), it is a live wrong answer and P0.

## Re-measured: the stop moved, the cause found, a design question (2026-12-23, cross-program sitting)

**On main `b0172ce3`** the row passes at the default ε and at 1e-12, and at 1e-6 it stops otherwise than the pin said (the nightly of 12-23, main `d35fffba`, is red on the pin for this reason). Two runs are now wrong, both unions, with one finding each:

- `prism ∪ cube`: `CensusUndecidable { a: Face(4v1), b: Face(11v1), reason: ThinInBand }`, the text `FLUSH_MEETING_UNDECIDED` ("they lie on one surface facing the same way, but where their boundaries meet … is not decided");
- `cube ∪ prism`: the same, on `Face(5v1)`, `Face(10v1)`.

The volumes match the closed form, and no other run of any pose is wrong. The pin is moved to this stop.

**Where it moved.** At ε 1e-6 the pin still held (the old `MayOverlap` stop) at `c9399435`, and it stops on the `ThinInBand` finding (`prism ∪ cube` only) at `e5137ad3`, the merge of PR 9693 (BOXFINISH, `boxfinish/same-side-overlap-undecided`), whose first parent `c9399435` is. `cube ∪ prism` joined later: the nightly at `d35fffba` (12-23) still names one run, so it came between `d35fffba` and `b0172ce3` (34 merges touching the geometry crates; not bisected). Its mechanism is the same, mirrored (below).

**The body.** The union returns the two operands whole, as two solids touching, with three records: the prism's top edge along x (`(0,0,1)`–`(2,0,1)`) on the cube's near face, its end `(0,0,1)` on that face, and its end `V = (2,0,1)` on the cube's lower edge `E` at `x ≈ 2`. The prism's face at x = 2 and the cube's side face at x ≈ 2 (the 4-wide cube's side lies on the wedge's half-side-2 square, tilted 1e-7) are one plane facing +x, and meet only at `V`. In that plane `E` passes `2.0e-7` below `V` and leaves it at 5.625° to the prism's top edge at x = 2 (`(2,0,1)`–`(2,2,1)`). So that edge crosses `E` `2.04e-6` along from `V`, and the prism face's corner overlaps the cube face by a sliver `2e-7` thick and `2e-6` long, well inside the band.

**The finding that left the boundaries unchecked** is pass 5's edge-edge reading of that top edge against `E` (`census::sweep_edge_edge` → `pair_edge_edge` → `crossing_reading`): the lines' crossing lies `2.040e-6` from the edge's end `V`, between ε and Kε, so `span_reading` escalates (`CensusEscalated`, `pm_census_ee_span`, margin `2.0405e-6`), while the gap reads Zero. The 2e-7 offset of `V` is magnified by 1/sin 5.625° ≈ 10.2 along the edge. Measured with a probe in `Declared::absorb` (not kept):

- before PR 9693 this escalation stood, and arm 2 of the cross-solid backstop then refused the solid pair (`MayOverlap`, "another finding left their boundaries unchecked");
- since PR 9693 the aligned face pair `(4, 11)` is an unread pair (`AreaUnread::Meeting`, `ThinInBand`, the region door refusing at the touching corner and the faces' own reading undecided). It absorbs the escalation (`Declared::absorb`, since the edges bound faces 4 and 11) and reports it as its own `CensusUndecidable`. It is not named alone (`AreaUnread::named` names `Meeting` only with `MayOverlap`), so the escalation is the one thing it stands for;
- in `cube ∪ prism` it is the same pair of edges under other keys (`Edge(13v1)` against `Edge(23v1)`, the same margin), absorbed by the face pair `(5, 10)`.

**Why the census does not decide it today.** The span question is in band, honestly: `V` is 2e-7 off `E`, and the crossing's place along the edge is known only to ε/sin θ ≈ 1e-5. The sibling pose `w345 nt e1 a3.8 d1e-7` is the same geometry at a 1.125° graze: `V` is again 2e-7 off the cube's edge, and the crossing lies `1.0186e-5` along, just past Kε. There the census ships a definite `EdgeEdgeCross`, which this file pins (`SHIPS_A_FINDING`) as FUSE's class, a contact the boolean owes a record for. So deciding the crossing here, as the vertex's touch, would also retire that pinned finding.

**The options** (several viable answers, so the row is `design: true` and no lane picks one):

1. **The row reads the census's in-band pair finding as in band.** In the census, a `CensusUndecidable { reason: ThinInBand }` stands only for escalations an unread pair absorbed: `name_unread_areas` names alone only `MayOverlap` and `NormalFault`. The kernel's own standing for it is `Refusal::InBand` (`ValidationError::refusal` in `crates/topo/src/validate.rs`), "no evidence the two solids interpenetrate". The row's prose accepts "an in-band census escalation", but its matcher (`check_pose`, the `escalated` closure) accepts only the bare `CensusEscalated`. The change would accept it beside the escalation, or count it per ε as `UNREADS` counts the unescalated self-touches. Four other sweep tests read an in-band result as the bare `CensusEscalated` too (`band_apart_partners_on_a_steep_ellipse.rs`, `parallel_cylinder_join.rs`, `a_pierce_held_in_a_curved_face.rs`, `point_touch_records.rs`), and none is red today; they are the other sites to weigh with it. Cost C. It widens what the row accepts, which the sitting's brief forbade doing to fit, so it is the orchestrator's or a designer pair's call.
2. **The census reads a line crossing as an end's touch when the end reads On the other edge.** Along one of two non-parallel segments, the distance to the other is convex, so their in-band meeting is one interval. Where an end of either edge lies within ε of the other edge, any crossing in band is that interval, which holds the end, and so is that end's vertex event (passes 1 and 2), not a proper interior crossing. This decides both unions here, since `V` is recorded on `E`. It also clears `w345` a3.8's pinned `EdgeEdgeCross`, contrary to the FUSE reading the file pins. It changes what pass 5 calls an interior meeting (D1's "a meeting on both interiors is owed the pair's edge-edge record"). The curved lane drops a meeting only where it reads within the band of an end's point (`Hit::End`), so nothing in the tree settles it. Cost M.
3. **The boolean records the edge-edge contact** of the top edge and `E` beside `V` on `E`: the fix direction the file names for `w345`'s class (`work/reachhold/boolean-door-runs-the-census-over-its-result.md`). Whether the census then confirms the record is open, since the confirm pass asks the same `crossing_reading`, which escalates here. Cost M to H.
4. **Leave the row pinned red.** The pose sits `2e-7` inside a 1e-6 band at a 5.6° graze: not everyday geometry, and nothing measured says the body is wrong.

The band stays P1: both bodies match their closed form, and the census's own reading says the two solids hide no overlap thicker than the band.

Reproduce: `CAD_TOLERANCE_EPS=1e-6 cargo test -p sweep --test all -- --exact near_tangent_pierce_poses::near_tangent_pierce_poses_build_their_closed_form_or_refuse_typed`, about 26 s in debug once built. Take the `pinned_red` wrapper off the test to see the findings.

## 2026-12-26: at 1e-6 the row now stops on another pin (CENSUSREAD)

On main `e5036646f6` the pin above no longer matches. The row stops first on
`w345 nt e1 a3.8 d1e-7, prism ∪ cube: the pinned findings moved (0 findings, pinned 1)`:
`SHIPS_A_FINDING` pins an `EdgeEdgeCross` that no longer ships. The poses'
count of undecided sides (`unreads`) comes after it, so at 1e-6 no run checks
that count. It was read off the poses' census findings directly: 7 on that
main, and 1 with PR 11081 (`w345 nt e1 a12 d1e-7, cube ∖ prism`).
