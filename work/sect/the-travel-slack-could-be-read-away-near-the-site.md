---
id: the-travel-slack-could-be-read-away-near-the-site
kind: issue
title: The join's travel margin pays a 2ε cot ψ slack that a tangent projection near the site would not
status: closed
opened: 2026-10-09
priority: P3
cost: M
refs: [4396]
closed: 2026-12-21
---


Found by PR 4396's fix pass, which built the slack.

## What

`crates/topo/src/boolean/join.rs` `travel` decides `turned_past` (the
axis-plane side, read as arc) against `off_conic_slack`, `2ε cot ψ`.
That is how far two sites, each certified only within ε of the conic,
can move a reading taken across the plane through the axis. On an
ellipse's flank it is `ε (k² − 1)/k`: 9.9 bands at `k = 10`, 60 at
`k = 60`. So partners closer than about that plus the band now escalate
(`bool_join_arc_clear`), where they are apart in space by much more
than the band.

The amplification belongs to the axis-plane reading, not to the sites.
Near the site, the projection onto the conic's tangent there,
`t̂·(p − site)`, is also the arc to first order, and a site's offset
across the conic moves it by second order only. The axis-plane side is
still needed far off, where the tangent projection stops being
monotone.

## Done when

`travel` reads the tangent projection where it is monotone (the two
agree in sign, and the conic has turned well under a quarter-turn),
and the axis plane elsewhere. The slack is then charged only where the
axis plane is read. `travel_rows`' 24 bands at `k = 60` then order
instead of escalating.

## A second cost: a partner at the half-turn

`germ_arm` (`bool_join_arc_ahead`) reads through `travel` too, so a
facing partner exactly at the germ's antipode, whose margin is zero,
reads `Ahead` only where the slack is itself within the band, that is
`cot ψ ≤ 0.5` at the germ's site. Elsewhere it escalates, at `k = 3`
(`t = −π/4` and `−0.2`) and at `k = 10` at every angle tried, where it
read `Ahead` before PR 4396's fix pass. Circles and `k ≤ 1.5` still
read `Ahead`. It was not reached end to end in 108 runs (leans
`k = 1.5`, 3 and 10). `travel_rows`'
`a_partner_at_the_half_turn_reads_ahead_only_where_the_slack_is_in_band`
pins it. A tangent-projection reading would not clear this one, since
the antipode lies on the plane, so it needs its own answer.

## Moved to SECTTAIL (2026-10-25)

From SECT, cut on its priority seam (SECT measured 46 budget points against 31) in a chat-approved refold. Read SECT's step 3 first: SECT's plan says several of these may close by retirement then.

Moved from SECTTAIL to SECT on 2026-11-02, by `git mv`, when SECTTAIL merged back into SECT: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so SECT and the three tracks cut from it (SECTTAIL, SECTRUNG, SECTSITE) came in under one budget.

## Closed (2026-12-21, SECTCONE U4, `sectcone/turn-lane-retires`)

Settled by retirement: `travel`, `turned_past`, `off_conic_slack` and `germ_arm` are gone. The germs that read them, the germs along a circle or ellipse edge, are ordered by their feet's parameter on the edge's carrier (`join::edge_facing`, `foot_travel`, `bool_join_foot_travel`), the orthogonal foot a closed form's loop certifies (`geom_brep::CarriedComponent::reads`), so a site's offset across the conic moves no foot and no slack is charged anywhere. No half-turn is read either, so the antipode's cost goes with it. Successor rows in `join::edge_foot_rows`: two partners 24 bands apart on the flank of aspect 60, each moved up to `0.9ε` either way across the conic, order (`a_site_moved_across_the_conic_keeps_its_order`); partners 24 bands either side of the antipode at aspect 10 order by travel, at `f64` and `Interval` (`a_partner_past_the_half_turn_is_ordered_by_its_travel`).
