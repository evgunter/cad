---
id: a-spline-faces-root-at-an-end-is-read-by-its-chord-not-the-ends-distance
kind: issue
title: spline_face::settle reads a root against a span end by the chord from the root to the end, not by the end's own distance from the surface (DL5.2)
status: open
opened: 2026-12-22
priority: P3
cost: C
---


Found by SCALAR's unit `a-recorded-end-is-crosss-meeting` (its PR's sweep), on SPLICE ground. Not measured: this is a reading by inspection, and no fixture reaches it yet.

**What.** `geom_brep::curve_face::spline_face::settle` (`crates/geom-brep/src/curve_face/spline_face.rs`) asks, for each admitted root, whether it is a span end's: `gap_as("spline_face_root_at_end", point, end, along)`. That decides the chord from the root's point to the end's point, reaching the root's `along`, and escalates in the band's gap.

DL5.2 (`crates/geom-core/README.md`, PR 9181) asks this of the model, in a form the crossing's sine does not enter: "whether the end's point lies within the band of the surface". On a shallow crossing the chord from the root to an end that reads ON can stand in the gap, or past the band, while the end's own distance is decided zero. The reading then escalates, or reports an inside root beside an end that is the meeting.

The ring composite's walk made the same change for its `past_the_end` arm in SCALAR's PR for `a-recorded-ends-shallow-meeting-refuses-since-its-window-became-a-run`. There, an end read ON is the end's meeting, with its run carried as the arc.

**What would close it.** A line × spline face fixture at a shallow sine, with a span end standing within ε of the face and its root more than ε along the line from it, read at the end's own distance. Keep out of an end the band reads in its gap: that is `[ev]` PR 9733's question.
