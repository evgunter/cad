---
id: a-boolean-that-glues-before-it-computes
kind: issue
title: A Boolean that glues before it computes: what must be true before a Boolean's sections are computed so that a pose within the band of a glue builds
status: open
opened: 2026-12-11
priority: P2
cost: H
design: true
---

A design question, to be weighed by designers before it goes to Ev. Filed by ONEROUND on 2026-12-11 when PR 8330, which built one answer, was retired as overtaken by main's `[topo.one-record]`.

## The two decisions on record

- **PR 8220 (Ev, 2026-12-04, "i think this makes sense; it sounds simpler, at least"):** the Boolean moves faces onto the kept record at its door, before it computes.
- **Main's `[topo.one-record.boolean]` (PR 8544, approved later):** the glue door only proposes pairs. Classes are formed at the output stage from the pairs lowered through the operation's lineage, and the output merge reads and acts on them. Nothing is acted on at the door.

Main is the one built. This row asks what the first would have bought, and at what price, as a problem, not as a solution.

## What acting at the door bought, measured

On PR 8330's head (retired), whose door read each face of a pair against the other's record over that face alone and moved the faces before the sections were computed:

| Body | `877b48a052` and main | PR 8330's head |
|---|---|---|
| wedge on a block, 5 and 60 degrees, standing and sunk, tilted +/-0.5 eps (48 results) | all refuse `Escalated Coincidence(CornerBound)` | all build at their closed forms: standing union 18 + sin(phi), intersection empty, A minus B 18, B minus A sin(phi); sunk union 18, intersection sin(phi)/2, A minus B 18 - sin(phi)/2, B minus A empty |
| a tool on a face a hundred deep, tilted +/-0.5 eps per unit | every operation refuses `CornerBound` | union 200.49, intersection empty, slab minus tool 199.99, tool minus slab 0.5 |

## What it cost as built, measured

| Body | Main | PR 8330's head |
|---|---|---|
| the walled body: a slab whose 50-long top leans 0.3 eps per unit, a wall, a level slab, cut by the wall's top half | all six operations build (union 104, A minus B 103, intersection 1) | all six refuse `NoRecordHolds` |
| the same, with a tool 0.2 short of the leaning top, turned 45 degrees | builds (104) | refuses `NoRecordHolds` |
| two cylinders end to end, the upper axis 0.9 eps off | all six build | all six escalate `Sectors` |

In the walled body, the cutting block's bottom touches each long top along an edge only, yet chains the two tops into one set that no record holds. In the cylinders, the upper wall is moved onto the lower's description, 0.9 eps off its own axis, before the sector reading meets its rim.

## The problem for designers

What must be true before a Boolean's sections are computed so that a pose within the band of a glue builds:
- which faces the sections must see on one record;
- how a set is bounded so that an edge contact does not chain records no record holds;
- how a moved face's rim stays where the sector and rim readings look for it.

## Related

- PR 8351 (with Ev): what ends on one record at the door, and Ev's question there, "what is the purpose of the gluing, more broadly?".
- `work/honeone/two-readings-of-one-carrier-stand-side-by-side-at-the-glue-and-the-class.md`.
- The probes: `oneround/one-record-on-main-probes`.
