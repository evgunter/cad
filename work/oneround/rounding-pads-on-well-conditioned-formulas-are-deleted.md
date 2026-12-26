---
id: rounding-pads-on-well-conditioned-formulas-are-deleted
kind: unit
title: Rounding pads on formulas that are already well conditioned are deleted: sixty sites in pair_section, curve_pair, implicit, props, geom, solid_contain and profile
status: closed
opened: 2026-12-11
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/pads-deleted
refs: [8299]
closed: 2026-12-15
pr: 9010
---


## The unit

U1 of the re-posing census (`analysis/oneround/reposing-census/units.md`
and `sites.tsv` on `oneround/reposing-census` at `a2addf0122`), under
Ev's answer on PR 8299. Sixty sites of disposition `d`: the formula is
already well conditioned (a product form, a convex blend, a shortcut
that falls back to the full reading), so its charge is a pad and goes,
with no re-posing. The groups are `pair_section` (`ruling`, `cones`,
`torus`, `cone_torus`, `farthest`, `gap`'s far-centre reading),
`curve_pair` and roots (`pose::up`, `window`, `circle_roots`,
`implicit::CEILING_PAD` and `circle_sphere_harmonic`'s chain,
`circle_torus::meridian`), the rest of `geom-brep` and `geom`
(`props::quad::rotational::end_slack`, `pcurve_cache::patch`,
`spline_implicit`, `carrier_speed`'s `DEFECT_ROUNDING`), and `topo` and
`profile` (`solid_contain`'s torus root slack and `reach_margin`,
`profile::seg`'s two clear-of-circle reads).

- **Not in this unit:** `topo::census::Stretch::closest`'s `less`, which
  the census lists here. `census.rs` is under PR 8333; the site goes
  with the span-projection unit that follows it.
- **The one hazard:** `spline_implicit::bracket` seeds its doubling
  search with the `f64::EPSILON·|q|` floor. Deleting the floor leaves
  the step at zero where `φ = 0` at the origin; the seed becomes a
  geometric one (the tube window's width).
- **What moves:** discriminant and slope signs within rounding of zero;
  `PadShort`. The lane measures base against head on bodies the suite
  does not hold and counts each verdict that moves.
- **What could newly refuse** (the census's reading, unmeasured): a
  cone or cylinder ruling pair whose discriminant is within rounding of
  zero reads a definite sign (a tangency read as two crossings or as
  none); `circle_sphere_harmonic`'s extremes at the band's edge. A class
  of valid bodies that newly refuses is reported to Ev before the unit
  lands (Ev's condition on PR 7140).

No door is added to `running` and no formula moves into one.

## Tier

M. A single FULL review on Fable 5.2: each deletion rests on a
conditioning argument a reader has to check, and the lane's battery is
the evidence for what moved.

## What did not go (PR 9010, its fix pass)

Struck from the sixty: the ten sites of
`world-difference-chains-exceed-the-admission-floor-at-the-diagonal`
(~~`torus::sphere_gap`~~, ~~the coaxial tube's rounding share~~,
~~`RuledCylinders`' discriminant and slope~~, ~~`cones::against_sphere`~~,
~~`cone_torus::apex_on_torus`~~, ~~`circle_torus::meridian`~~,
~~`seg::segment_clear_of_circle`~~, ~~`solid_contain`'s torus root
slack~~ and ~~`reach_margin`'s incidence pad~~), which kept main's
charge then. That row has since closed: all but the two in `solid_contain`
lost it, and those two are
`solid-contains-torus-roots-and-reach-incidence-divide-by-what-may-vanish`.
Also struck: ~~`implicit::circle_sphere_harmonic`'s chain~~, ~~`window`'s
`along_b` terms~~ (its skew term went with that row) and ~~`carrier_speed::DEFECT_ROUNDING`~~, which are
not pads; ~~`reach_margin`'s `terms` charge~~ (germ's far-centre
residual); and the census's `b` sites and `gap`'s far-centre group
(`site-rounding-charges-owed-a-re-posing`, "Corrections to the census").
What went: the ruled cone's discriminant and slope widens, `Cell::new`'s
hair, `level_on`'s centre charge, the `up` lifts and `up` itself,
`circle_roots`' angle charge, `CEILING_PAD`, `end_slack`'s factor,
`seg::end_clear_of_circle`'s charge, and the bracket's floor (now a seed
from the window).

## Closed

Merged as PR 9010 on 2026-12-15. The row was left open on the tracker by an oversight and closed on 2026-12-18 (found by the definite-sign re-scoping).
