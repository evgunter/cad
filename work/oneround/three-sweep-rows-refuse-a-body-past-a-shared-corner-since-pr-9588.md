---
id: three-sweep-rows-refuse-a-body-past-a-shared-corner-since-pr-9588
kind: issue
title: Three slow sweep rows refuse where they built since PR 9588's enclosure rule: a shallow dome's hollow, two donuts' germ mint, curved unions past a shared corner
status: open
opened: 2026-12-28
priority: P2
cost: M
---


## What

Three slow rows of `sweep::all` turned at ONEROUND's PR 9588 (`3b289eb4f8c`, "A proof claims only what is true of every value an enclosure holds"; green at `fff221fe307` just before it; bisected over main's merges from the 12-27 nightly's `654cfd53fa`). Bisected locally by GREEN lane B. Each still reads so on main `97d835719df`.

- `a_shallow_dome_holds_at_its_circle::a_shallow_dome_holds_along_its_circle_at_f64`, at 1e-6: the row was pinned on EMBEDWALK's BandGap of the hollow (`work/embedwalk/a-shallow-domes-hollow-refuses-bandgap-on-a-stalled-bracket-at-1e-6-since-the-share-nothing-bracket.md`). The hollow at gap 1e-9 now refuses a cell (`CellReceipt { .., refused: 1, .. }`) where the BandGap was.
- `germ_torus_components::two_donuts_in_general_pose_pass_the_germ_mint`, at the default and least ε: placement 1 reads `["body Some(Seamed)", "body Some(Seamed)"]`, where the row wants every placement to pass the germ mint.
- `review_arm_vs_reach_probes::review_curved_unions_are_one_embedded_solid_past_the_shared_corner`, at the default and least ε: at lb = 0.04, B ∪ A reads `Refused(Uncertified { .., shared: Edge(..), arm: Departure, spent: Some(40) })` where the row wants one embedded solid.

PR 9588 lands a rule Ev agreed to on 12-24 ("a proof claims only what is true of every value an enclosure holds") and says that no body in its suites that main certified newly refuses. These rows are slow-set rows, and each now refuses or reads otherwise; so they are not re-blessed, and each is pinned at main's reading (GREEN lane B, round 13).

## What would close it

For each, decide whether the new refusal is what the rule asks (then the row states it, with the rule) or whether the certificate claims less than it can here (then it is mended so the body certifies again).
