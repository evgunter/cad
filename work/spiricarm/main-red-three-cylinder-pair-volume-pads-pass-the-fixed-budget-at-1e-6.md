---
id: main-red-three-cylinder-pair-volume-pads-pass-the-fixed-budget-at-1e-6
kind: issue
title: Main red at eps 1e-6: three cylinder x cylinder rows hold their closed form in an enclosure wider than the fixed 1e-7 pad budget (verbs_germarms2 x2, verbs_cylcyl_r1_review_probes)
status: closed
closed: 2026-12-22
branch: spiricarm/cylinder-pair-pad-ceiling
pr: 9831
opened: 2026-11-14
priority: P1
cost: M
---


Found by GREEN's ε 1e-6 lane (`green/eps-1e-6`), from nightly 43371638371 (main `e36675c1`). Red at ε 1e-6 only.

**What fails** (`CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p sweep --test all -E 'test(=<name>)'`, on main `b363f5fa1`):

| row (`sweep::all`) | first message |
|---|---|
| `verbs_germarms2::a_rod_through_a_drum_wall_builds_at_its_sliced_volume` | `drum ∪ rod: OK BAD t2=true t3p=true cert=true operand=true v=1.667873349 pad=3.7e-7 want=1.667873349` |
| `verbs_germarms2::the_fenced_poses_keep_their_own_outcomes` | `unequal radii, direct: OK BAD t2=true t3p=true cert=true operand=true v=14.935301415 pad=7.6e-6 want=14.935301415` |
| `verbs_cylcyl_r1_review_probes::every_reachable_crossing_pose_refuses_typed_or_answers_correctly` | `perpendicular unequal radii/union: OK BAD t2=true t3p=true cert=true operand=true v=81.651534548 pad=2.1e-6 want=81.651534544` |

No volume is wrong: each body passes its four checks and its enclosure holds the closed form (the first two agree with it to the nine places printed; the third reads 81.651534547 against 81.651534544, 3e-9 off inside a pad of 6.7e-6). The line reads `BAD` because the enclosure's half-width is over `VOLUME_PAD_BUDGET = 1e-7` (`crates/sweep/tests/common/differential.rs`, `Budget::Fixed`, through `outcome`), a fixed number at every ε. Each row stops at its first `BAD` line, so its other poses and ops are unread at 1e-6.

**When.** The nightly's 1e-6 row passed the second and third on 11-03 (main `2d9dc809`) and failed all three on 11-04 (main `63cbd7c3`); the first is not in the 11-03 run and was red the first night it ran. The pads have widened since: `1.6e-7`, `3.8e-6`, `3.4e-6` on 11-04.

**Bisected, first-parent, at ε 1e-6:** the second and third rows are green at `b2337e9e4`, `c02eb40cf`, `d6d0a7fe2`, `6775be78c`, `c053873aa` and `aef1e5892`, and red at `898df16c9`, the merge of PR 6478 (`spiricarm/rotational-lane-cylinder`), whose first parent is `aef1e5892`. The first row arrived in that merge and was red at 1e-6 when it arrived. Before the lane these runs refused at the volume lane; since it they build, and the lane's pad at 1e-6 is over the budget.

**Same shape as a closed row.** `main-red-two-cylinder-sphere-volume-pads-pass-their-ceiling-at-1e-6-since-the-sphere-lane` (PR 6840) found the cylinder × sphere rows holding an ε-scaled pad to a fixed `1e-7`, and moved them to the resolution ceiling with measured guards. `cylinder-sphere-pad-ceilings-speak-four-vocabularies` is the class.

**Owed.** Decide which side is wrong, as that row did: if the rotational lane's pad on these chorded walls is ε-scaled by construction, the three rows read a ceiling stated from the resolution (`judged_at_resolution`) with a measured guard; if not, the pad is too wide. Do not move the budget to fit the number. Say why the pads doubled between 11-04 and 11-13.

**Pinned** (`green/eps-1e-6`): each row is under `test_utils::pinned_red::row` at ε 1e-6, on its whole first line, the pad's printed digits included, so the pin reds if the pad moves either way. Take the pins off with the fix.

Another pair on the same pad (GERM's sector-order2 lane, 2026-11-20):
`a_near_right_angle_drum_pair::a_turn_a_microradian_short_of_square_builds_at_its_sliced_volume`
(two `cyl(0.5, 1.0)` drums, B turned `π/2 − 1e-6` about `x` and moved
by `(0.3, 0.2, 0.1)`) builds both unions at the closed form 2.660151791
with pads 2.5e-7 and 3.2e-7 at 1e-6, pinned there; at the default band
and 1e-12 the pads are 4e-10 and 3e-12.

## Another pair, and the perpendicular pad moved (2026-11-25, SSIARITH)

The crossed-cylinder row's tall thin pose (radius 0.2 over z ∈ [−8, 8]
through radius 3 over [−1, 1] turned π/2 about y) now answers every op,
and at 1e-6 holds each closed form in an enclosure past the budget:
union pad 5.8e-7, subtract 4.4e-7, intersect 5.8e-7 (`OK BAD`, release,
main `6003877ad8`). At 1e-9 and 1e-12 it is SOUND. The row reaches its
perpendicular pose first at 1e-6. That pose's own line had moved on
main by then, `v=81.651534548 pad=2.1e-6` where the pin read
`v=81.651534547 pad=6.7e-6`, and the row is re-pinned on the new whole
line (`ssiarith/tall-thin-limb-2`, PR 7781). — (SSIARITH orchestrator)

## Closed (2026-12-22)

The budget was the wrong side. These bodies' pads are the rotational
lane's honesty pads (each chord's distance from its pcurve image,
carried into the flux: `geom_brep::props::quad::rotational`'s module
docs). They do not move with the resolution: on main `f7da57a21b`, at
ε 1e-6, every body here reads the same pad at 1.024e-3, 1e-5 and 1e-6,
and a finer ask is refused typed (`MassPropsError::ResolutionFinerThanEps`,
DESIGN.md: the model defines its measures only to ε). They do move
with ε. So a fixed `1e-7` is a budget an ε-1e-6 run of these bodies
cannot meet at any resolution, and no pad was narrowed.

The rows now read each crossed run through
`differential::off_at_resolution`: `judged_at_resolution`'s ceiling on
the operands' area (`crossed_cylinders::Cylinder::area`), plus a
measured guard at 4x the widest pad at 1e-6, 1e-9 and 1e-12
(`differential::guard_at`). Rows moved, pins off, all SOUND at every ε
locally (1e-6 debug; 1e-9 debug for `verbs_germarms2`, release for the
rest; 1e-12 release):

| row | 1e-6 | 1e-9 | 1e-12 |
|---|---|---|---|
| `verbs_germarms2::a_rod_through_a_drum_wall_builds_at_its_sliced_volume` | 1.24e-7 | 4.0e-11 | 1.1e-12 |
| `verbs_germarms2::the_fenced_poses_keep_their_own_outcomes`, unequal radii | 2.6e-6 | 7.8e-10 | 1.2e-11 |
| the same, skew axes | 1.4e-6 | 8.7e-10 | 3.1e-11 |
| `verbs_cylcyl_r1_review_probes::every_reachable_crossing_pose_refuses_typed_or_answers_correctly`, perpendicular | 2.1e-6 | 3.5e-9 | 4.0e-11 |
| the same, skew axes | 4.8e-6 | 8.7e-9 | 5.6e-11 |
| the same, tall thin | 5.8e-7 | 1.7e-10 | 4.1e-12 |
| `a_near_right_angle_drum_pair`, both turns | 3.2e-7 | 3.5e-10 | 3.3e-12 |

`a_near_right_angle_drum_pair::the_filed_turn_builds_at_its_sliced_volume_at_the_default_band`
asserted `OK BAD` at 1e-6 (the budget's reading, in place of a pin);
it now asserts SOUND there. The parallel pose of the r1 row keeps
`outcome`: its walls are split along rulings, not chorded.

**Why the pads doubled between 11-04 and 11-13.** Not bisected. PR 6864
(`pcert/check4-parts-by-turn`, merged 11-12) made check 4 read a curved
chart's net first at `Parts::ByTurn`, whose stated envelope is 1.6x
(median) to 2.1x the eight parts', and that envelope feeds the edge's
residual bound (`certify::stated_bound`) and so the honesty pads; its
own census measured cylinder x sphere pads 1.54-1.94x wider
(`work/pcert/check-4s-first-reading-states-an-envelope-up-to-twice-the-eight-parts.md`).
The date and the size fit. The pads have since fallen: on current main
the three rows read 1.24e-7, 2.5e-6 and 2.1e-6 at 1e-6, against the
pins' 3.7e-7, 7.6e-6 and 2.1e-6; what narrowed them was not traced.

**Sweep.** Shape: a row holding a curved boolean's volume pad to a
fixed number at ε 1e-6 (`pinned_red` pins carrying `pad=`, `OK BAD`
expectations, `VOLUME_PAD_BUDGET` and other fixed pad constants). Hits:
the four pinned rows and the filed-turn row (fixed here);
`parallel_cylinder_join.rs`' `OK BAD` pins (no pad: the volume is off by
2e-7, a different defect); `a_closed_conic_in_the_partners_face.rs` and
`review_arm_vs_reach_probes.rs` (`t3p=false`, not a pad);
`continuation_pose.rs`, `crossing_equal_rods.rs` and
`a_closed_conic_in_the_partners_face.rs`' `ellipse_pad_ceiling` (fixed or
per-ε ceilings that hold at 1e-6, already the class row's census). Blind
spot: a row with no pad ceiling at all cannot match a budget pattern;
the second pass looked for volume asserts within `± pad` with nothing
bounding `pad`, and found five cylinder-pair rows, added to
`cylinder-sphere-pad-ceilings-speak-four-vocabularies`.

