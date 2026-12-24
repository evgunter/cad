---
id: a-loop-the-chart-singularity-walk-cannot-certify-is-exempt
kind: issue
title: A loop the chart-singularity walk cannot certify a winding for is exempt from tier 3
status: closed
opened: 2026-10-30
closed: 2026-12-24
priority: P3
cost: M
---


## What

Where no closed form reads a loop's side of a chart singularity (a cone
loop, or a sphere loop with an edge that is not a circle arc), the
reading walks the loop through the chart
(`geom_brep::chart_singularity::walk_loop`, `chart_singularity.rs:835`),
certifying every step to turn by less than a sixteenth of a turn about
the surface axis. Where it cannot, `locate` answers `Unread::Loop`
(`chart_singularity.rs:668`) and tier 3's chart-singularity arm exempts
the face (`crates/topo/src/validate.rs:8223`; the not-yet-checked list
names it):

- a sample with no chart point away from every singular point;
- a step the refinement cannot certify within `WALK_BUDGET`
  (`chart_singularity.rs:779`) or its depth: a curve near the axis that
  the speed bound reads as possibly turning round it;
- an edge with no speed bound: a rational spline (see
  `a-sampled-edge-the-chart-singularity-reading-cannot-settle-is-exempt`);
- a loop winding more than once (row:
  `geom-brep/tests/chart_singularity_locate.rs`
  `a_loop_winding_twice_and_an_unsettled_carrier_are_exempt`).

A step within reach of a singular point that lies ON the loop is read as
the detour round it and is not among these. Import refuses the same
reading (`unreadable`).

## Owed

A walk whose turn bound follows the carrier locally (as the sampled
distance's row owes), and a statement of what a loop winding twice is:
no face of this kernel, which tier 1 or 2 should refuse before tier 3
reads it. Coupled to
`work/restfront/loop-readers-each-derive-a-corners-turn-with-no-shared-loop-walk.md`,
whose shared walk this one can become.

Filed by the RESTCURVE implementer in PR 6054's fix pass (adjudication
A2, Q6).

## Tier 3 no longer walks (two-leg path, 2026-11-02)

Tier 3's chart-singularity arm reads a singular point's side through the
face's point-in-face door (`boolean::cycle_side`, every surface cycle
kept), and places it on the boundary by
`geom_brep::chart_singularity::place_on_boundary` (`the-sphere-door-has-no-two-leg-path-so-a-pole-beside-a-slim-lune-reads-in-band`). It no
longer calls `locate`'s side reading or `walk_loop`, so the tier-3
exemption this row names is gone; the doors' own residue replaces it
(`work/restfront/the-region-arm-is-silent-on-spline-faces-and-off-admits-edges.md`).
Import still walks (its normalization runs before a body exists, at
`crates/step-import/src/normalize/singularity.rs`: `scan` through
`locate`, `holds`, and `nappe`'s `walk_loop`), so this row stays open as
import's exemption, and the retirement of `walk_loop` waits on
`work/importgate/import-reads-a-chart-singularitys-side-by-the-chart-walk-tier-3-is-to-leave.md`.

- 2026-11-02 — moved from RESTCURVE to RESTFRONT by `git mv` when RESTCURVE merged into RESTFRONT, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and RESTCURVE had fallen far under it).

## Closed (2026-12-24, tracker clean-up): merged into `import-reads-a-chart-singularitys-side-by-the-chart-walk-tier-3-is-to-leave`

Tier 3 reads a singular point's side through the face's door since 2026-11-02, so only import still walks. That row retires the walk from import, and the loops it cannot certify are listed there.
