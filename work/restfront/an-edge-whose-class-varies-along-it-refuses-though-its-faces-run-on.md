---
id: an-edge-whose-class-varies-along-it-refuses-though-its-faces-run-on
kind: issue
title: An edge that reads a corner at one station and a tangency at another refuses, though its faces run on
status: closed
opened: 2026-12-24
priority: P3
cost: M
refs: [a-joint-a-hair-off-tangent-refuses-the-body]
closed: 2027-01-02
pr: 10403
---

`crates/topo/README.md` ("How the wedge at an edge is read") says of faces
whose outward normals agree that they part at any angle, curvature and
width, and that nothing more is asked. Check 4 still asks one thing more: it
refuses an edge where one station decides a corner and another a tangency
(`geom_brep::MixedStations::Class`, and `WedgeWalk::changes` where a station
in the band stands between them), though the normals agree at every station.

A face that narrows along the edge is enough to read so, with no change in
how the surfaces meet: the class is levered at the face's extent, so one
angle reads as a corner where the face is wide and as a tangency where it is
narrow. Unmeasured: no body is known to refuse for it alone.

**What it waits for.** The refusal also catches a class that does change,
which the README's rule does not call illegal either, and an edge kept open
that turns from a crease into a tangency has to be one that no reader takes
for either. `EdgeClass::Open` says that already, so the change is
`topo::edge_wedge::edge_at_rest` taking `Mixed(Class)` with the undecided
ones and `changes` keeping only the change of convexity, with the rows of
`crates/geom-brep/src/edge_wedge.rs` that pin `Mixed(Class)` at rest turned
round. A change of convexity stays refused here: it is a vertex's.

## Closed

By PR 10403. A crease is two lengths of the whole edge (C7), so a corner at
one station and a tangency at another are one class: `MixedStations::Class` is
gone, and `WedgeWalk::stations_differ` keeps only the change of convexity.
Where the whole edge's reading does not prove the crease, check 4 keeps the
edge `EdgeClass::Open` as its faces run on.
