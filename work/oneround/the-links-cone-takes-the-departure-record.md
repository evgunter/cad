---
id: the-links-cone-takes-the-departure-record
kind: unit
title: The link's gathered cone, tangent fan, horn and apex lobe take departures, not vectors scaled by a lever
status: dispatched
opened: 2026-11-30
priority: P1
cost: H
parent: unsourced-levers-await-a-source
branch: oneround/link-departure
---


The link's unit of the departure records program (named "not this unit" in `a-sector-bound-is-a-departure-record-not-a-scaled-vector`'s brief). The link still takes a bound as one vector scaled by a lever: `topo::census`'s `departure` (the seam, named temporary there: the record's direction at the old lever, a line's chord or a curve's extent from below) feeds `TangentFan::Corner`'s `d0`/`d1` and `ApexLobe.ends`; `link::second_order::reach` reads a scaled vector's norm through the point door; `second_order::thorns`' `along(d, l)`; `link` `fan`'s rim at `reach · 1.01 / cos(π/8)`, hand-written slack.

**Wanted:** the gathered cone, the fan, the horn and the apex lobe take `topo::star::Departure` (a ray of the cone is a real point or a departure read at both bounds); the census seam `departure` is deleted.

## The unit (specified 2026-12-05)

Built on PR 7634's branch (`oneround/ev-sector-bound`, at `7202169fe5`, which holds `sector-departure`), with its PR against that branch. Letter H; a dual review, a concurrent pair. Reason: every touch analysis of the Boolean reads the link, the unit changes what each ray of its cone is levered at, and it builds on text Ev let go ahead unsure of its soundness (PR 7634: "it can go ahead and we'll see if the reviewers find any issues").

**The design** (two designers, settled in rounds 2 to 8; `work/oneround/log.md`, 2026-11-23 and 2026-11-24):

- **A ray of the gathered cone is a displacement.** Its readers take signs of distances inside the cone's own picture and hand out a `Material`, so a ray that is not a real point of the body holds a `topo::star::Departure` (a unit direction and its reach at both bounds) and is read at both bounds through the one both-bounds door, deciding only where they agree. The departure holds its lever's two sides and no second measure of extent.
- **What takes departures:** `TangentFan::Corner`'s `d0`/`d1`, `Horn.ends`, `ApexLobe.ends`, and what `second_order` reads of them (`reach` reads a scaled vector's norm through the point door today; `thorns`' `along(d, l)`). The census seam `departure` (`topo::census`, named temporary there) is deleted.
- **The face-tie fan stays a named construction.** `rest::judge` probes points of its chords as positions, and its rim is an enclosure of the face sized from the face's cover. Its hand-written slack (`reach · 1.01 / cos(π/8)` in `link`'s `fan`; the same factor in the chord reading's doc) goes: the `cos(π/8)` is the octagon's geometry, the `1.01` is not.

**Not this unit:** part B (`the-bound-side-reading-takes-the-departure-record`: `bound_side::first_order_as`, `Behind::CurvedEdge.extent`, `conic_bend_side`); the three claim types of PR 8239 (nothing here mints or names them); the other records (`PlannedRun.order`, editor-core's carrier reach, `Leg::arm`, `SectionOval::extent`); the removal of `Lever::length`; the bare arms of `Margin::over_lever`; the deletion of the `unsourced` doors (a site that falls lowers its count). No door is added to `geom_core::running` and no formula moves into one (PR 8299).

**Acceptance.** No field or parameter of the link, its cone, fan, horn or lobe is a vector scaled by a lever; no site of the link reads one bound; the seam is gone; `lever-sources.counts` and `lever-doors.counts` fall for the files touched and rise nowhere. Measured against the base per decision, on the f64 and `Interval` lanes at ε 1e-9 and 1e-12 (the suite also at 1e-6): the old lever beside the new bounds at every ray decision, both signs, and the straddles by predicate; what replaces the fan's `1.01` and every verdict that moves with it. Every verdict that moves is reported with its direction; **a class of valid bodies that newly refuses goes to Ev on the PR before it lands** (PR 7140). The soundness of PR 7634's three sentences, as the link uses them, is a claim the lane tries to break and says so where it strains.

## Read against the tree (2026-12-05)

Read by the implementer lane on `3685e22f6`, before any building. Findings only.

1. **Readers form positions out of several rays at once, each ray at its own lever.** A corner's fan (`link::corner_fan`) places its first ray at `apex + d0` (the seam's length for `d0`), its last at `apex + d1`, and its turned rays (quarter, half, three quarters) at the lesser of the two; the edge and inside fans and a cleared disc (`link::fan`) place a rim at the face cover's radius. Readers that combine them:
   - `Link::pieces`: a cut is `ray_meets(p, m, r, (a, b))`, the meet of the ray through `r` (any ray of the link) with a wedge's far side `a`–`b`, so it moves with the ratio of `a`'s and `b`'s levers, and with `r`'s.
   - `rest::sectors_material`: each piece's probe `c0.mid(c1)` (two cuts), the `ladder` probes `c0 + (c1 − c0)·t`, `Cone::winds(q, w)` between probes of two sectors at their own levers, and `near(q) = within(p, q, link.ball)`.
   - `Link::of`: `ball` is the least `to_segment(p, (a, b))` over every wedge, a far side's clearance of `p` (two levers per wedge); `reach` the farthest ray point.
   - `rest::slit`: a wedge's middle `a.mid(b)` placed against another sector.
   - `second_order::thorns`: `Cone::material_round(ray, rd)`, the horns' ray at their cycle's least arm read against the sectors at the sectors' own levers.
   With each departure known only within `[below, above]`, a distance read off such a position is linear in several independent levers, with coefficients of either sign: the picture with every ray at its bound from below and the picture with every ray at its bound from above do not bound it (its extremes lie at the mixed corners). `geom_brep::decide_at_lever` takes one lever, `decide_at_levers` two read together (below with below, above with above); neither covers these.
2. **Every one of these readings decides through `link::metric`** (`settle_as`, `sign_as`, `sign_over`, with a `Reading`: the slack over the tie, the charged first-order residue), whose docs call it the one door every verdict sign of the touch analysis comes through. `geom_brep::decide_at_lever_off` carries a gap but no slack and no charge. And a reader hands out a `Material` or a `TouchVerdict` out of a chain of decisions, not out of one margin.
3. **Readings already at one lever:** `rest::whole_nappes` and `rest::at_apex` (the least reach over every lobe's ends), `second_order::thorns`' polygon (the least reach over the cycle's horns), `second_order::cusp` (the lesser of its two departures). The face-tie fan's rim (`link::fan`, the edge and inside tangent fans and `FaceSector::cleared`) is a position sized from the face's cover, as the design says, not a departure.
