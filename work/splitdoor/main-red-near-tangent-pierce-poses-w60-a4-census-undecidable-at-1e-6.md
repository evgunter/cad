---
id: main-red-near-tangent-pierce-poses-w60-a4-census-undecidable-at-1e-6
kind: issue
title: Main red at ε 1e-6: near_tangent_pierce_poses' w60 nt e1 a4 d1e-7 prism ∪ cube fails tier 3′ CensusUndecidable
status: closed
opened: 2026-11-01
closed: 2027-01-02
priority: P1
cost: M
branch: splitdoor/pierce-beside-a-touch
refs: [a-vertex-on-edge-record-alone-is-never-read-as-a-touch]
pr: PRNUM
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

The band stays P1: both bodies match their closed form, and the census's own reading says the two solids hide no overlap thicker than the band.

Reproduce: `CAD_TOLERANCE_EPS=1e-6 cargo test -p sweep --test all -- --exact near_tangent_pierce_poses::near_tangent_pierce_poses_build_their_closed_form_or_refuse_typed`, about 26 s in debug once built. Take the `pinned_red` wrapper off the test to see the findings.

## The cause has moved, and the fix is decided (2026-12-26, three designers)

The reports and two prototypes are on `analysis/design-fork/a-crossing-within-the-band-of-an-edges-end`.

**What is on main now** (measured by all three at ε 1e-6). PR 11045 settled the two edges: an end within ε of the other edge's line owns the meeting, so no reading divides by the sine there. Both pins of `near_tangent_pierce_poses.rs` are out of date:

- `w345` a3.8 ships no `EdgeEdgeCross`. What is left is one `BoundaryCrossesItselfUndecided`, `PieceInBand`, at V, which the test counts under `UNREAD`.
- `w60` a4 stops, in both unions, on the cube's edge `E` against the prism's **top face**: `CensusEscalated`, `ContainRead::Vertex`, margin `2.0405e-6`, and the solid pair's `MayOverlap` follows from it.

**The cause.** The census's edge × face pass (`EfPair::on_signs`) places the point `q` where `E` meets the face's plane, which is V's height off `E` over the sine, and asks `contain` which cell holds `q` (`pierce_inside`). That asks more than "inside or not", about a place that is no distance of the model.

**The answer.** The operation's records are right. For an edge whose ends stand on opposite sides of the face's plane:

1. `q` decided inside the face, past the band of its whole boundary: a pierce, as today.
2. Otherwise, where `E` meets the face's boundary (a corner on `E`, or a boundary edge that crosses it) and stays within ε of the plane from there to `q`: no pierce. The meeting is that boundary cell's, whose own pass asks for its record and reads its sides.
3. Otherwise as today, refusals included. An end or a corner in the gap refuses on its own distance.

It is the rule of C5 in `crates/geom-brep/README.md` ("A crossing's side of a face's boundary is asked of the span"), which the Boolean follows already (`boolean/face_reading.rs`). So nothing ratified changes, and it does not go to Ev.

Two of the designers would let the boundary's touch take a crossing decided inside the face too. Not taken: past such a `q` the edge stands definitely behind the face, inside it, which is a real pierce, and a prototype that did so lost real pierces in five `pierce_fuzz` tests. "Is `q` inside, whichever cell else" is smaller, and it answers for one sign of V's offset and refuses for the other.

Both prototypes pass every `w60` a4 union with no finding.

## Stopped: with the crossing given to the touch, a recorded overlap passes (2026-12-26)

The answer's second step is built on `splitdoor/pierce-beside-a-touch` and does
not land. Its safety rests on the touch's own pass reading the sides, and for a
pair of solids whose only records are vertex–edge, edge–edge or edge–face ones
the gate reads no side and probes no vertex
(`work/atrest/declared-only-meetings-clear-at-the-census-gate-unread.md`, its
last section, with the bodies). On main the pierce's escalation is what refuses
such a body where the crossing is placed in the band's gap; where it is placed
on the boundary main passes it already.

**The answer also has to say what "not decided inside" is at a box.** Taken
as "the containment door refused", it reads a real pierce as nothing at
`Interval` wherever the crossing's box is wider than the band: three
`pierce_fuzz` tests went red. It holds only where the refusal's whole reading
lies short of the band's escalation, so that no member is decided inside.

**The undecided sides at 1e-6** (CENSUSREAD, PR 11081). The test stops before it counts its `UNREAD` poses, so no run checks that count at 1e-6. Read off the poses' census findings directly it was 7 on main `e5036646f6`, and is 1 with PR 11081 (`w345 nt e1 a12 d1e-7, cube ∖ prism`).

## Closed (2027-01-02): the crossing is the touch's

PR 11081 closed the gate's hole, so the answer above is built on main. The cause
had not moved: on main of 2027-01-02 both unions of the pose were left with the
cube's edge against the prism's top, `CensusEscalated`, `ContainRead::Vertex`,
margin `2.0404594e-6`, and `MayOverlap` from it. Both unions of `w345` a4
`+1e-7` held the same escalation, which the test accepts.

`census::pierce_inside` is the rule: where the containment door refuses with a
reading wholly in the band, and the edge meets the face's boundary within the
band's zero of the plane, there is no pierce. A box wider than the band refuses
as before. All four unions now pass tier 3′ with no finding.

`near_tangent_pierce_poses` passes at 1e-6, 1e-9 and 1.37e-12 with both pins
out. `UNREAD` at 1e-6 is 1, as on main (`w345 nt e1 a12 d1e-7, cube ∖ prism`, a
solid's touch with itself that no reading decides). The 9 that was measured on
the first prototype was before PR 11081.

The rows are `crates/topo/src/census/pierce_beside_touch.rs` and
`near_tangent_pierce_poses::a_crossing_in_the_band_of_a_touch_is_the_touch`.
