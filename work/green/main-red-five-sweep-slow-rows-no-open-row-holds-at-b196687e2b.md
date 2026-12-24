---
id: main-red-five-sweep-slow-rows-no-open-row-holds-at-b196687e2b
kind: issue
title: Main red (slow set, default ε): five sweep rows red at b196687e2b that no open row holds — two cavity caps across their hyperbola, the curved keel, the aimed ray's seam-split census, the tilted rod's other spins
status: closed
opened: 2026-12-06
closed: 2026-12-24
priority: P2
cost: M
---



## What

Measured on 2026-12-06 by EMBED's `embed/wedge-clears` lane in the gate
profile (dev, opt-level 1), ε 1e-9 (the default), slow set included
(`--ignore-default-filter`). The sweep run was stopped at about 1032 of
4304 tests, so this lists only the rows reached by then. These five
rows fail on main `b196687e2b`, and on `embed/wedge-clears` at
`87c90e8e5e` with the same panic text, so they are main's. No open
`work/` row names them; the rows that did name some of them are closed
(`work/green/main-red-eighteen-sweep-analytic-rows-red-on-main-at-the-default-eps.md`,
`work/green/main-red-the-aimed-ray-seam-split-census-misses-its-settle-floor.md`,
`work/onehome/a-closed-keel-in-the-section-plane-divides-the-section-into-two-regions.md`).

- `a_cone_cavitys_cap_holds_across_its_hyperbola::the_three_quarter_frustums_cavity_cap_and_cone_hold_across_their_hyperbola`
  (`crates/sweep/tests/a_cone_cavitys_cap_holds_across_its_hyperbola.rs:239`):
  "the frustum as built: the cap and the cone across their hyperbola"
  reads `Refused(Uncertified { cap, cone, Edge(hyperbola), Departure })`
  where the row asserts `Embedded`.
- `a_cone_cavitys_cap_holds_across_its_hyperbola::the_wedges_cavity_cap_and_cone_hold_across_their_hyperbola`
  (same line): the wedge as built, the same refusal.
- `a_curved_keel_in_the_plane::a_curved_keel_in_the_plane_splits_sound_and_sections_with_no_spur`
  (`crates/sweep/tests/common/bores.rs:99`): "the V turned -20°, its tip
  0 ε off the plane": the split's finish refuses with
  `TiedVertexUnread { cause: CurveAlike }`.
- `an_aimed_ray_from_far_reads_a_split_side_right::the_seam_split_census_reads_no_side_inside_out`
  (`crates/sweep/tests/an_aimed_ray_from_far_reads_a_split_side_right.rs:163`):
  at `φ −2.83, ψ 2e-7, L 0` a side refuses on the ellipse's own rounding,
  `Pcurve { Certify { Escalated { EnvelopeTerm(FidelityV) } } }`
  (`pcurve_envelope`, margin 1.86e-9 against the band 1e-9).
- `germ_tilted_rod::other_spins_and_steeper_tilts_refuse_at_their_germs`
  (`crates/sweep/tests/germ_tilted_rod.rs:360`): at β 0.5 and 0.6, each
  spin reads five `loop guard Torus × Cylinder` refusals where the row
  wants another sequence.
  (`work/green/the-tilted-rods-other-spins-row-runs-past-two-hours-at-1e-12-locally.md`
  is open, but it covers the row's run time at 1e-12, not this reading.)

The other twelve rows red in the same run at both trees are held by open
or parked rows. Not traced; not bisected.

## Closed (2026-12-24, tracker clean-up): merged into `the-tilted-rods-other-spins-row-runs-past-two-hours-at-1e-12-locally`

Of the five, only the tilted rod is carried there. The two cavity caps hold since `234d2db0d`, the curved keel's split finishes on its lips' record, and the aimed ray is VIGIL's open `main-red-the-seam-split-census-refuses-a-side-on-a-pcurve-envelope-escalation`.
