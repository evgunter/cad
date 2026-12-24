---
id: a-short-span-within-the-band-from-end-to-end-is-answered-as-a-meeting-not-as-lying-on-the-surface
kind: issue
title: a short span within the zero band of the surface from end to end, both ends decided on, is answered as one end's or an inside meeting, not as lying on the surface
status: open
opened: 2026-12-23
priority: P2
cost: M
design: true
---


Filed by SPLICE's gap-end lane, 2026-12-23, from the review of PR 9793 (`splice/gap-end-escalates`).

## The finding

Take a unit circle crossing a sphere of radius 2 at slope 1e-2, ε 1e-12, its parameters measured from the crossing. `cross` answers:

- span `(0, 3e-11)`: `[End(Start)]`. The stop stands 0.30ε off, 3Kε along from the crossing.
- span `(−3e-11, 3e-11)`: `[Inside]`. Both ends stand 0.30ε off.

Each span lies within the zero band of the sphere from end to end. C5's end rule reads it so: a root joined to both ends by runs on the surface belongs to neither end, and stands where its chords put it. So the kernel's answers are the ratified rule's (PR 9733; PR 9793 makes `cross::owed_ends` and `conic_oracle::settled_outside` state that one rule). On main they are the same answers.

What the rule does not settle is whether such a span is a meeting at all. A span on the surface from end to end is what `Pose::Lies` says of a whole carrier. A short span within the band throughout is answered instead as one crossing, placed at an end or inside. A reader that walks the span sees one point where the surface holds a whole stretch.

## The question

When a span stands within the zero band from end to end, both ends decided on, should `cross` answer it as lying on the surface (a coincident stretch, the band's to call), as a meeting the rule places, or as a refusal? This is the end rule's ground (C5), so it is a design question for Ev, not a lane's choice. It is not the gap-end unit's: that unit owes an end in the gap, and both ends here are decided on.

## What would close it

A ruling on the shape of the answer, then `pose` or `cross` building it, with the two spans above as its rows.
