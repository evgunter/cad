---
id: conic-germs-pair-order-is-unargued
kind: issue
title: The free pair order (first_pair) is argued for straight germs only: two conic-germ poses still escalate on bool_join_nearest between mutual pairs
status: closed
opened: 2026-10-12
priority: P2
cost: M
closed: 2026-12-21
---


Found by FLUSH's two-pinch proof lane (PR 4769) in its fix pass.
`boolean::join::first_pair` reads the order among a round's pairs as
free only where three things hold: every germ's nearest partner is
mutual, every germ is straight, and the band has `K > 2`. Its doc
comment carries the argument. The straight premise is what makes a
germ's scan rank its candidates by one number each, the chord, with
each reading the difference of two of them. That is what lets a scan
that has lost non-winning candidates keep its winner.

Along a conic, `nearer_along` ranks differently. Two sites within
`bool_join_chord`'s zero of each other read as one site and fall to
the chord. Otherwise the sign of `turned_past` is read from the
*incumbent's* site, cleared of `off_conic_slack`. That margin
approximates arc length only near the incumbent (`travel`), so it is
not a difference of one number per candidate, and the chained-tie
bound in `first_pair` does not carry over as written. Whether it is
1-Lipschitz in the site is unargued.

Two poses with all-mutual conic germs still escalate on
`bool_join_nearest` between disjoint pairs:
- `crates/sweep/tests/band_apart_partners_on_a_steep_ellipse.rs`,
  `k = 10`, at every ε (margin −3.3 zero). With the conic arm free,
  this pose went on to `interval_span_forward`
  (`work/hone/an-ellipse-arcs-span-is-levered-by-its-global-speed-floor.md`).
- `crates/sweep/tests/germ_plane_torus_frame.rs`,
  `a_nearest_tie_in_band_on_a_bar_across_the_hole_escalates_by_name`,
  at ε 1e-6. With the conic arm free, it reached the dispatch.

## Done when

Either the conic ranking is argued to keep a scan's winner as
candidates go (one number per candidate up to a bound that `K`
absorbs), and `first_pair` admits conic germs with a conic row in
`first_pair_rows`; or a pose is found where a conic tie moves the
matching, and the escalation is pinned as honest.

Moved from FLUSH to HONEJOIN on 2026-11-20, by `git mv`, when FLUSH merged into HONEJOIN: FLUSH held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEJOIN carries.

## Closed (2026-12-21, SECTCONE U4, `sectcone/turn-lane-retires`)

Settled: the ranking this row questioned (`nearer_along`'s `turned_past`, read from the incumbent's site and cleared of `off_conic_slack`) is gone. Every conic germ's candidates are now ranked by one number each, its foot's travel along the germ's carrier, each comparison the difference of two such travels (`join::along_sign`, `bool_join_foot_travel`): a carried section's component, or the closed conic of the circle or ellipse edge a germ runs along (`join::edge_facing`). Straight germs rank by their feet on the germ's line (`bool_join_line_travel`). And `first_pair`'s all-mutual freeness no longer rests on the straight premise: it is the involution theorem (`work/onecopy/an-argmin-by-decided-comparison-is-spelled-three-ways.md`), which reads no ranking, and `first_pair_rows` holds conic rows, each read on the germs' feet on an ellipse of aspect 10: `an_all_mutual_round_on_a_conic_is_free_of_its_pairs_in_band_order` (an all-mutual round whose two pairs' chords read in band commits in either scan order, red where the round is free of nothing or the feet are read the wrong way round or unwrapped), the counterexample `a_tie_between_mutual_pairs_beside_a_non_mutual_germ_refuses`, and two rounds not all mutual that the retired half-turn ordered otherwise (`two_pairs_of_one_chord_the_half_turn_parted_tie_and_refuse`, `a_round_not_all_mutual_commits_by_the_chord_where_the_half_turn_chose_otherwise`; added in PR 9734's fix pass, which also deleted the earlier circle block of `an_in_band_order_is_free_exactly_where_the_round_is_all_mutual`: it read only the chord, so it could not fail as conic). The two poses named above ride the carried lane since PRs 7354 and 9507 and are held by their own rows (`band_apart_partners_on_a_steep_ellipse`, `germ_plane_torus_frame`'s pinned tie row); this unit did not re-measure them.
