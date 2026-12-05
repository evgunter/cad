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
