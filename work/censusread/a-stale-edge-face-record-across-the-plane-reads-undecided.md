---
id: a-stale-edge-face-record-across-the-plane-reads-undecided
kind: issue
title: An edge–face record of an edge that crosses the face's plane steeply, away from the face, reads undecided and not stale
status: open
opened: 2026-12-26
priority: P3
cost: C
---

Found by SPLITDOOR's lane on records that name an edge
(`splitdoor/edge-records-are-read`), which leaves this reading as it was.

**What happens.** A bar of diamond section lies along `x` with its top ridge
at `z = 1`, and a second one along `y` stands on it. A record that the ridge
lies in one of the upper bar's two upper faces is false: the ridge meets that
face's plane two units of length away from the face, at 45°. The confirm
answers `CensusEscalated` with the margin `2.83 ε` of `CensusRead::SpanGap`,
at ε = 1e-9 and at 1.37e-12, and not `StaleContactDeclaration`.

**Why.** `on_plane` (`crates/topo/src/census.rs`) gives an edge that crosses
the plane the run within the band's zero of it, `2ε / sin θ` long.
`run_in_plane_face` then decides that run's length against the band before it
asks whether the face holds the cell. For every angle between 11.5° and 90°
the length is between 2ε and 10ε, so it is in band wherever the face is.

The body refuses either way, so no verdict of a body hangs on it: what is
wrong is what the refusal says.

**Owed.** A record whose edge is decided outside the face where it meets the
plane reads stale. To ask first whether the face holds the cell would do it.
