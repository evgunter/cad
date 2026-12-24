---
id: the-turn-lane-retires-and-conic-edge-germs-order-by-foot
kind: unit
title: The frame lane's turn ordering retires: the germs along a conic edge, plane × plane and two cones through one apex order partners by foot parameter
status: closed
opened: 2026-12-21
priority: P1
cost: H
parent: conic-germ-pairs-rank-by-the-frames-turn-not-the-foot-parameter
branch: sectcone/turn-lane-retires
pr: 9734
closed: 2026-12-21
---


U4 of the units on `conic-germ-pairs-rank-by-the-frames-turn-not-the-foot-parameter`. U1 (PR 7354), U2 (PR 9507) and U3 (PR 9603) are closed; this is the last unit, and landing it closes the parent ("the frame lane's turn ordering is gone").

**Review tier: dual** (orchestrator, 2026-12-21): it retires the ordering every remaining conic germ uses, a broad change that is hard to undo, and U3 needed two fix passes. Difficulty letter: H.

## Spec

1. **Survey first.** After PR 9603 the turn ordering (`Turn::facing`, `germ_arm`, `travel`, `turned_past`, `off_conic_slack`; `bool_join_arc_ahead` / `_travel` / `_clear` / `_slack`) serves plane × plane (a line by construction), two cones through one apex (rulings through it) and the germs along a conic edge (`along_edge_conic`, `germ_branch`'s `Only` lane), plane × cone's among them. PR 9603's body, "What U4 will find", is the starting map; confirm it and find any other reader.
2. **Foot ordering for each.** A germ along a conic edge orders partners by foot parameter on the edge's own carrier (it has no face-pair section). Plane × plane and the apex rulings order on their line's parameter. Where a pose has no carrier the foot can be read on, stop there with a typed refusal and file it rather than keeping a frame.
3. **Delete the turn lane.** Remove the frame lane's ordering and its predicate names once nothing reads them; keep PR 9603's typed refusal on an open conic (`plane_cone_carried_rows::a_pose_that_carries_nothing_refuses_typed`) and the line pair's straight read (the two virtual-apex rows). The retirements the parent names (SECTTAIL's two travel-slack rows, FLUSH's `conic-germs-pair-order-is-unargued`) are closed with the change if it settles them; otherwise say why.
4. **Tests.** Retarget the walk-order and frame rows; a moved golden or frame is re-baselined with its reason. Generic poses (oblique axes, moved apexes, every operand order), ε 1e-6, 1e-9, 1e-12.

## Survey (2026-12-21, `sectcone/turn-lane-retires`)

PR 9603's map, checked against the tree at `e270ca79ca`:

- **The turn ordering served one lane, not three.** A `Turn` was made
  only where `germ_section_loops` returned a `SectionLoop`, and after
  PR 9603 only its along-edge arm did: a germ along a circle or ellipse
  edge (`along_edge_conic`), the edge's conic centre's axis line.
  `pair_section_frame_at` answered `None` (straight) for plane × plane
  and two cones through one apex, and `NoArm` or a desync for every
  curved pair. So plane × plane and the apex rulings never reached
  `Turn`: they took the straight chord test (`facing`'s `None` arm,
  `bool_join_facing`) and were ordered by the chord (`nearest_sign`,
  `bool_join_nearest`). PR 9603's map listed them as the turn's; the
  spec's item 2 for them is the chord giving way to the line's
  parameter.
- **Readers the map did not name**, all on the same edge lane:
  `one_site` / `one_site_segments` (a one-site record's two germs read
  by `rotational_sense` about the edge's axis, and the pierced-wall
  check keyed on the frame); `SegmentPair::read` (`germ_section_frame`,
  read for the one-site loop's antipode `c + (c − p)` in the germ
  normal's reach ball, the only production read of a conic centre in
  `join.rs`, its `conic-centre-datum` pin); and `nearest_sign`'s
  `GermArm` (the half-turn before the chord, inside `first_pair` and
  `along_sign`'s last reading).
- **Off the production path**: `travel_rows`, `self_check_rows`'
  `ArcFacing` row, `first_pair_rows`' conic rows, `foot_rows` and
  `join_walk_order_rows` (`germ_arm(None)`), `recourse_roster`'s
  `travel` entry, `refusal_routes`' `SelfCheck::ArcFacing`, and the
  predicate-dimension audit's four `bool_join_arc_*` rows.
- Kept, not ordering: `chord_join`'s plane wall lane, the edge-plane
  lane's chord, and the kind dispatch that proves a pair straight
  (`pair_section_frame_at`, `FrameError`, `FrameExtent`).

## What moved

- **Germs along a conic edge order by foot on the edge's carrier.**
  `join::germ_locus` reads a circle or ellipse edge's whole carrier as
  a closed form's loop (`GermLocus::Edge`, `EdgeLoop`, through
  `geom_brep::CarriedComponent::closed_loop`, which the classification's
  closed components now share). `edge_foot_of` reads a site's certified
  orthogonal foot on it (`CarriedComponent::reads`) and the way the germ
  leaves (`bool_join_edge_heading`: the germ's unit direction against the
  carrier's derivative, metres per unit of parameter); `edge_facing`
  faces two germs leaving opposite ways and hands their travel round
  the conic to `foot_travel`, the carried lane's tail (`along_facing`'s,
  factored out: `bool_join_foot_ahead`). The feet are read once per
  operation through `SectionTable::germ_foot`. Partners order by
  `bool_join_foot_travel`, as a carried section's do.
- **Straight germs order on their line's parameter.** `straight_facing`
  (the chord test, `bool_join_facing`) hands the partner's foot on the
  germ's line, the germ's unit direction against the chord
  (`Faced::Line`, `Ahead::Line`), and `along_sign` orders two by
  `bool_join_line_travel`; two sites within the band of each other are
  one site, read by the chord, as on the carried lane. Plane × plane,
  the apex rulings (with their own-ruling test), the held-off plane ×
  cone line pair at the face's reach (with its one-line test) and a
  straight edge's germs take it.
- **The one-site loop** reads its two germs' headings on the edge's
  conic, and its antipode is the carrier's point half a period on from
  the site's foot.
- **Gone**: `Turn` and its module, `GermArm`, `travel`, `turned_past`,
  `off_conic_slack`, `germ_arm`, `turn_of`, `Sense`, `rotational_sense`,
  `RADIAL_GERM`, `SectionLoop`, `germ_section_frame`,
  `germ_section_loops` (now `germ_locus`), `facing` (now
  `straight_facing`), `one_loop`, `SelfCheck::ArcFacing`, and the
  predicates `bool_join_arc_ahead`, `_travel`, `_clear`, `_facing`.
  `pair_section_frame_at` answers `Ok(())` for a proven straight pair.
  `nearest_sign` is the chord alone.
- Kept: PR 9603's typed refusal on an open conic and the line pair's
  straight read (`face_pair_section_loops`, `face_line_pair`,
  `on_one_line`, unchanged).

## Measured (2026-12-21, PR 9734)

Against main `a045fe24d0`, hosted probes with the slow set: every row red on the head is red on main the same way, and no other, at the default ε (`topo`, `sweep` and `geom-brep` in full), 1e-6 and 1e-12 (the touched rows: those the edge-lane-straight mutant turns red, and the join, carried-lane, plane × cone and `pair_section::` rows). Run ids on the PR and in `work/sectcone/log.md`.


## Fix pass (2026-12-21, PR 9734's dual review)

The edge lane's desync guard is restored in `germ_locus` and the foot cache holds each foot with its lane (`FootLane`); rows pin the heading's scale, an all-mutual conic round, the two rounds the half-turn ordered otherwise, a near-line straight germ and the antipode's half period. Filed from the review: `two-sites-on-one-conic-edge-give-pairs-of-one-chord-that-now-tie`, `a-conic-edge-reads-no-foot-on-a-tight-or-a-kilometre-ellipse`. Measured again on `093516bda7e` against main `ffbf7a45e42` at the default ε (`topo`, `sweep`, `geom-brep` whole), 1e-6 and 1e-12 (the touched rows): the same rows red on both, and no other (`work/sectcone/log.md`).
