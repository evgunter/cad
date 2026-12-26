---
id: a-near-square-rod-minus-a-box-refuses-its-departure-in-band-since-8579
kind: issue
title: A rod tilted 4 to 6 escalate/r off square, minus a box, refuses its subtract on SectorPairRead::FaceDeparture in band since PR 8579, reading a synthetic divider span cut at its arm and tangent to the box face by construction
status: open
opened: 2026-12-09
priority: P2
cost: M
refs: [a-sphere-section-edge-within-the-band-of-its-partner-refuses-its-departure, the-turned-capped-tubes-union-refuses-a-ruling-side-its-subtract-and-intersect-part, the-microradian-drum-unions-sector-bound-reads-no-departure-at-1e-12]
---

Filed by GREEN (branch `green/square-rod`, PR 8845) greening
`work/green/main-red-a-near-square-rod-minus-a-box-refuses-at-the-default-eps.md`.

## What

`sweep`'s `near_circular_sections::a_near_square_rod_minus_a_box_builds`
and `::a_turned_near_square_rod_minus_a_box_builds` (both slow set):
the disk of radius `r` about `z` extruded over `[0, r]`, turned `θ`
about `y`, minus the box `[-2r, 2r]² × [r/2, 2r]`. The box face
`z = r/2` crosses the rod's wall at a right angle to within `θ`. The
tilts are the file's `gap_sines` / `dense_sines`, scaled to the band:
`sin θ = k·escalate/r` for `k ∈ {4, 6, 10, 16, 25, 40}`, and two more
from the pose band. Both rows built every site at its closed-form
volume before PR 8579.

Since PR 8579 (`splice/germ-plane-since-7920`) the sites with
`r·sin θ = 4·escalate` and `6·escalate` refuse
`Escalated { Coincidence(SectorSide, Moot) }` on
`topo::SectorPairRead::FaceDeparture`, at every scale and every ε row. Every other
site builds at its closed-form volume.

The same sites refuse at every ε row (probe runs 48478327332 at the
default ε, 48479247782 at 1e-6, 48480010896 at 1e-12):

| row | refusing sites | `r·sin θ` | margin, in units of ε | band |
|---|---|---|---|---|
| as built (9 sites) | tilt 0 at r 1e-2, 1, 1e2 | 4·escalate | -4.82 to -4.90 | (ε, 10ε) |
| turned (56 sites) | tilt 0 at r 1 … 1e2 | 6·escalate | -7.34 to -7.36 | (ε, 10ε) |
| turned | tilt 5 at r 1 … 1e2 | 4·escalate | -4.89 to -4.90 | (ε, 10ε) |

At ε 1e-6 the as-built row tilts 4 mrad at `r = 1e-2`, where its margin
is -4.820e-6. Elsewhere the tilts are below 1e-5 rad.

The refusing window is about `8ε < r·sin θ < 82ε`: the reading
`0.1224·r·sin θ` lies in `(ε, 10ε)`. It is a stress pose scaled to the
band, not an everyday one. Hence P2, beside its 8579 siblings: the drum
(`the-microradian-drum-unions-sector-bound-reads-no-departure-at-1e-12`,
P2, closed 2026-12-20: it builds at 1e-12 since PR 9591) and the capped tube
(`the-turned-capped-tubes-union-refuses-a-ruling-side-its-subtract-and-intersect-part`,
P3).

**Open re-band trigger (unmeasured).** The window scales as
`r·sin θ·(1 − cos(arm/r))`, so a divider with a short arm could bring
it to ordinary tilts. If a measurement shows a refusal at an everyday
tilt, this row is P0.

**Bisected** with hosted `probe.yml` on the merge's two parents, at
default ε only:
- `34ebbacc2e^1` (`a567e859fd`) builds both rows (run 48470735080);
- `34ebbacc2e` (PR 8579's merge) refuses both (run 48470745630).

The nightly agrees: the 12-06 nightly's junit (`277805638c`) passes
both rows at the default ε, 1e-6 and 1e-12. 12-07's (`059359cd12`)
fails them.

## The mechanism (read in code, not instrumented)

- `topo::boolean::sectors::section_span` builds the divider's span:
  - the span is the cylinder face's section through the vertex where
    the seam ruling pierces the box face;
  - it sweeps `min(arm/speed, π/2)`, which is 0.5 rad at an arm of `r/2`.
- `geom_brep::curve_face::carrier_distance::departure` samples the free
  far end first. That reads `r·sin θ·(1 − cos 0.5) = 0.12242·r·sin θ`.
  - This matches the readings to five digits: -4.897e-9 at
    `r·sin θ = 4e-8`, and -7.345e-9 at `6e-8`.
  - Six readings fit it. The ratio drifts to 0.1205 at 1e-6 as built,
    where `sin θ = 4e-3` is no longer small at `r = 1e-2`.
- **Against the closed sphere row**
  (`a-sphere-section-edge-within-the-band-of-its-partner-refuses-its-departure`).
  - Like that edge, this span lies within the band of the box face over
    its whole length.
  - Unlike it, the span is a synthetic divider, cut at its arm and
    tangent to the box face by construction: its direction at the
    vertex, `y`, is the section's own. It is not a real edge of the
    model.
  - The rod and the box are not tangent anywhere. The pre-8579 reading
    built the right body without the divider's side.

## Reproduce

`gh workflow run probe.yml --ref <branch> -f package=sweep -f filter='test(near_circular_sections::) & test(rod_minus_a_box)' -f slow=true [-f eps=1e-6|1e-12]`.

After merge the rows pass on the pin. Drop the pin to see the refusal.

## The pin

Each row reads every site. A site that builds must meet its
closed-form volume. A refusal other than this in-band escalation stops
the row. The row ends on the list of sites refusing in band on
`topo::SectorPairRead::FaceDeparture`, and the pin
(`test_utils::pinned_red::row`, every ε row) matches:
- the count;
- each refusing site;
- each site's reading, both margin and band.

The pin goes red when any site builds or refuses otherwise. Delete it
when the subtract builds every site.

## 2026-12-17: the same reading on a box turned `20ε` against a cylinder, every op (SECTCONE, PR 9526's review)

A review probe of PR 9526 (`sectcone/judge-7354-moves`, head
`ba0f63707`, default ε) posed `sweep`'s `section_end_poses` square box
off its row: the unit cylinder (`0 ≤ z ≤ 1`) against the box
`[−3, 3]² × [−1, 0.5]` turned `t` about `y` through `(0, 0, 0.5)`. At
`t = 2e-8` (`r·sin θ = 2·escalate`) ∪, ∩ and ∖, in both orders, refuse
`Escalated { Coincidence(SectorSide, Moot) }` on `topo::SectorPairRead::FaceDeparture`,
margin `-2.448348559895212e-9`. That is this row's `0.12242·r·sin θ` to
five digits, inside the window above. At `t = 3ε` and `9.5ε` every op
builds. So the window reaches a union and an intersect too, not only
the subtract.

**A notch whose face stands through a joint (2026-12-26, ε = 1e-9).** A
prism of depth 0.4 from a line of 0.05 that runs into an arc of radius 1,
the line leaned δ off the tangent there, minus a brick with one face square to
the unleaned line and through the joint, its floor and roof inside the prism at
0.1 and 0.2. At δ = 5e-9 and 1e-8 it refuses
`Coincidence(SectorSide, Moot)` on `geom_brep::EntersRead::Enters`, at
0.3·δ. At δ = 0, 3e-9, 1e-5 and 1e-2 it builds, and so does a brick that
passes the prism's whole depth, at every one of these.
