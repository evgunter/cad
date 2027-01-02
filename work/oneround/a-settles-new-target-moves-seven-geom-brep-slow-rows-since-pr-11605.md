---
id: a-settles-new-target-moves-seven-geom-brep-slow-rows-since-pr-11605
kind: issue
title: Seven slow geom-brep rows turned by PR 11605's settle: a far pair and a sliver refuse on other limbs, and five cone-pair arcs leave their node off its ray
status: open
opened: 2026-12-27
priority: P2
cost: M
---


## What

Seven slow rows of `geom-brep::all` turned red at ONEROUND's PR 11605 (`33a3f5633c1`, "A settle's target is its place as well as its residual"; green at `4135d15b0cb` just before it). Bisected locally by GREEN lane B over main's merges from `977a256b55` at the default ε. The PR's own run was geom-brep's fast set and sweep's slow set, so these rows were not in it. Each still reads so on main `8d9204a1f14`.

- `m5_pr7_ssi::a_far_quadric_pair_outside_the_box_refuses_by_its_step_budget` (`crates/geom-brep/tests/m5_pr7_ssi.rs`): a cylinder and a sphere at 1e8 m still refuse, but on `Escalated { decision: StepProgress }`, a step's progress at 5.37e-9 m in a band of [1e-9, 1e-8], where the row expects `SsiError::StepBudget`. At every ε. Since PR 12424 the row is `a_far_quadric_pair_outside_the_box_refuses_as_no_step_keeps` and expects this refusal alone: at 1e8 m a state is rounded by more than ε, so its step is held in the band, and no budget would help.
- `m5_pr7_ssi::a_sliver_the_march_could_step_through_refuses_as_near_tangent`: the pair β = 3, g = 1e-3 still refuses, but as `CertificateEscalated { limb: Tube }` on `SectionLimbRead::TubeTransversalityStraddle`, over [−2.49e-3, 2.88e-4], where the row expects the march's step refused in the band over a straddling tube. At every ε. The row's comment says an older trace refused on the tube itself.
- Five rows of `cone_pair_section` fail one check (`crates/geom-brep/tests/cone_pair_section.rs`, `carried_node_ends`' tangent test): a carried arc's tangent at its node runs off the node's ray, cosines 0.953 to 0.989 where the row wants over 0.99. `a_crossing_tangencys_arcs_are_carried_to_it`, `a_crossing_near_the_generator_is_carried_to_it`, `a_moved_crossing_is_carried_to_it`, `a_moved_cone_pairs_crossing_is_carried_to_it` and `moved_grazes_and_lobes_are_carried_to_their_crossings`. Red at 1e-9, green at 1e-6. At the least ε all five fail otherwise, and also only since this merge (all green at `4135d15b0cb` there): the carry answers `Desync("a marched arc's end names another ray than its tube's last box's sector")`, the desync of SECTCONE's `a-crossing-tangent-within-the-band-names-no-ray-of-its-node`.

The far pair and the sliver refuse as before, on another limb. The five cone rows are the ones that matter: an arc that leaves its node off the node's ray is a wrong arc, or a ray read off where the settle now stops.

## What would close it

For each: either the settle's new stop is right and the row states the refusal it now gives, with the reason, or the settle is made to land where the row expects. For the cone rows, find whether the arc or the ray is off: the settle now ends at a place as well as a residual, which may stop an arc's end short of the node it should reach.

All seven are pinned at main's reading (GREEN lane B, round 12); a fix takes each pin out.

## Two more at the least ε (GREEN lane A, round 14, 2026-12-28)

`a_cone_pairs_crossing_is_carried_to_it` (the narrow cone) and
`a_turned_graze_is_carried_to_its_crossings` (the graze under motion 0,
both orders) fail at ε 1.37e-12 with the desync the five rows above give there,
"a marched arc's end names another ray than its tube's last box's sector", and pass
at the default ε and 1e-6. Both pass at `4aa4b173b6d` and fail at `33a3f5633c1`
(this PR's merge), checked locally, as does `a_crossings_lobes_are_carried_to_it`,
held on `work/oneround/a-crossings-lobes-desync-at-the-least-eps-after-a-settle-reads-its-place.md`.
Both are pinned at the least ε, citing this row, from
`work/green/main-red-a-crossings-lobes-end-off-their-tubes-ray-at-the-least-epsilon.md`.

## The cone rows' place in the code (SECTARMS, 2026-12-29)

It is the settling inside a node's cube (`ssi::march::NodeExit::enter`), and not the
step into it, which another fix cures
(`work/oneround/a-node-pair-turned-refuses-at-the-default-eps-since-pr-11815-and-at-the-least-since-pr-11605.md`).
The settling halves a sample's distance to the node down to 64 ε and asks of each
sample its distance alone, not its direction. Traced over the crossing rows, samples
stand within 0.1° of their arc down to 1e-6 m from the node, 6° off at 5e-8 m and up
to 50° off at 1e-8 m. The arc is off, and the ray is not. The fix is being built.

The sliver is pinned on
`work/ssi/main-red-six-ssi-rows-pinned-before-the-fits-last-changes-since-pr-11224.md`:
it stops at an earlier wall, which certifies.

## The far pair is settled (2027-01-02)

Its new refusal is the right one, and the row states it, as
`a_far_quadric_pair_outside_the_box_refuses_as_no_step_keeps`, without a pin.
Coordinates at 1e8 m stand 1.5e-8 m apart, fifteen times the row's ε of 1e-9, so a
step's end rounds off the locus by more than ε at any length. Traced: 40 steps are
taken, most after halvings, and the last is halved nine times, from 2.7e-6 m to
5.4e-9 m, which is in the band. Before PR 11605 the states settled less closely, and a
step is kept within ε of the residual its state settled to, so more steps passed and the
march ran to its budget.

What is left here is the cone rows.

## The turned graze at the default ε (LATHE, 2027-01-02)

`a_turned_graze_is_carried_to_its_crossings` no longer passes at the default ε. It used to refuse its
seed there (`SeedInNode`). Since LATHE's PR 12537 the sweep gives another witness, so the
pose is marched, and an arc leaves its node off the node's ray as in the five rows
above, by up to 20° at the node and at most 0.15° from 1e-6 m out. It is pinned at the
default ε with them, and the same fix takes the pin out. The bodies that the pose makes
are right: 24 Booleans at 1e-9 and 1e-6 hold their volumes, pass tier 3 and answer their
points.
