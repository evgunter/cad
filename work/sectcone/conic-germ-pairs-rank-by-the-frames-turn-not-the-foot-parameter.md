---
id: conic-germ-pairs-rank-by-the-frames-turn-not-the-foot-parameter
kind: issue
title: The conic germ pairs still on the frame lane rank partners by the frame's turn, not the section value's foot parameter
status: closed
opened: 2026-10-31
priority: P1
cost: H
closed: 2026-12-21
---


Filed by the SECTARMS orchestrator (2026-10-31) from its survey of
`the-walk-order-is-spelled-twice`.

## What

The boolean's join orders a germ's partners along a section in two ways:

- **The carried lane** orders by foot parameter on the section value:
  `along_facing` → `Along { travel, speed }` → `nearer_along`'s first
  branch (`bool_join_foot_ahead`, `bool_join_foot_travel`). It serves
  only pairs that `geom_brep::pair_section` builds.
- **The frame lane** orders by the frame's turn: `Turn::facing`,
  `germ_arm`, `travel`, `turned_past`, `off_conic_slack`
  (`bool_join_arc_ahead` / `_travel` / `_clear` / `_slack`). It serves
  every conic germ pair still routed `Elsewhere`: plane × cylinder,
  plane × sphere, plane × cone, sphere × sphere, plane × torus, and the
  equal-radius cylinder bisector ellipses.

SECT's ratified design says foot parameters replace frames
(`work/sect/plan.md`, "The design"). The frame lane's spelling retires
only when those pairs move onto the value, and no row names that move.

## Done when

The conic pairs are on the section value, ordered by foot parameter, and
the frame lane's turn ordering is gone.

Landing this also retires SECTTAIL's
`the-travel-slack-could-be-read-away-near-the-site` and
`the-travel-slack-charges-a-partner-at-the-sites-cot-psi`, and FLUSH's
`conic-germs-pair-order-is-unargued`. The bisector ellipses depend on
the crossing-node question under
`skew-cylinder-germ-pair-has-no-section-frame`.

## Surveyed (SECTCONE, 2026-11-21)

- **The bisector ellipses are already done.** They ride the carried lane with nodes on the value (PRs 6405 and 6466; `work/sectarms/skew-cylinder-germ-pair-has-no-section-frame.md`, closed 2026-11-04), so the crossing-node dependency above has fired.
- **What remains:** plane × sphere, sphere × sphere, plane × cylinder, plane × torus and plane × cone.
- **A consumer of `Turn` the row did not name:** the germs along a conic edge (`along_edge_conic`, `germ_branch`'s `Only` lane). They have no face-pair section, so retiring `Turn` needs a foot ordering on the edge's carrier.
- **Cut into three units:**
  - `the-plane-and-sphere-conic-pairs-on-the-section-value` (U1, dispatched);
  - plane × torus (U2);
  - plane × cone and the turn lane's deletion (U3, which waits on the cone's region and tangency lever from `the-cone-has-no-implicit-enclosure-or-metres-conversion`).

## Closed (2026-12-21, U4, `sectcone/turn-lane-retires`)

Done as the row says. U1 to U3 put plane × sphere, sphere × sphere, plane × cylinder, plane × torus and plane × cone on the section value (PRs 7354, 9507, 9603); U4 (`the-turn-lane-retires-and-conic-edge-germs-order-by-foot`) ordered the last readers by foot parameter: the germs along a circle or ellipse edge on the edge's carrier (`join::edge_facing`), and straight germs on their line's parameter. `Turn`, `germ_arm`, `travel`, `turned_past`, `off_conic_slack` and the predicates `bool_join_arc_ahead`, `_travel`, `_clear`, `_facing` are gone. The retirements named above: SECTTAIL's two travel-slack rows (now under `work/sect/`) and FLUSH's `conic-germs-pair-order-is-unargued` (now under `work/honejoin/`) are closed with U4, each with what settled it.

