---
id: iso-bounded-domain-compares-a-joints-two-ends-with-a-few-ulps-slack
kind: issue
title: clearance::iso_bounded_domain compares the two row ends at every joint with a few-ulps slack and joins nothing by key: a third reading of a joint outside the lift and the certificate
status: closed
opened: 2026-12-05
closed: 2026-12-24
priority: P3
cost: M
---


## Finding

Read, not measured: by EMBED's joint-probes lane on main `00b58e1e4`
(2026-12-05), sweeping for readers of a chart image's own end. Filed
by the EMBED orchestrator.

`iso_bounded_domain` (`crates/topo/src/clearance.rs`) reads, at every
joint of a face's boundary, the two adjoining images' ends and accepts
them as meeting within a few ulps (`meet`). It joins nothing by key.
The lift (`topo::pcurves::Lift`) is the ratified home of a joint's
chart point (`crates/topo/README.md`, "A loop's position in its face's
chart"), and Ev approved on PR 7991 that a reader working in enclosures
read a joint once, as one enclosure of the joint's point and of both
images' values there. This reader is a second place, with a slack of
its own.

No body is known to be read wrongly by it.

## What a fix needs

After EMBED's unit
`the-lift-states-one-held-line-breaks-its-runs-and-gives-a-joint-whole`
lands, read the joint from the lift's whole-joint accessor here and
drop the slack; measure what moves. It is not part of that unit or of
the certificate's half that follows it.

## Closed (2026-12-24, tracker clean-up): fixed

`clearance::iso_bounded_domain` compares no two row ends and has no slack. It reads every
joint once from the lift (`Lift::joint_point`), and each image runs from its joint to the
next one's.
