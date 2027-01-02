---
id: a-step-round-an-outline-that-is-not-convex-is-parted-by-its-sides
kind: unit
title: releases_along parts a step whose outline is not convex by boxes along its sides
status: closed
opened: 2026-12-27
closed: 2026-12-27
priority: P1
cost: M
parent: a-body-releases-by-the-outline-of-its-shadows
---

`topo::releases_along` (`crates/topo/src/release.rs`) parted the shadows of
two faces by a strip, a ring or the rim of a convex hull. None of them
parts the end of a boss from the face round it where the outline between
them has a hollow corner. So a boss or a pocket in the shape of an L on both
sides of a plate was left undecided.

It is now parted by its sides: what two shadows have in common is in narrow
boxes along the sides of one outline, straight sides and arcs of circles
alike, and the boxes are charged as strips and rings are. It is asked of
plane faces alone, and nothing asks whether two edges touch. The argument
is in the module doc ("By its sides"), and the reading in the plane is
`crates/topo/src/shadow.rs`, whose tests hold the charge to the widest
disc found in both outlines. The rows on bodies are `hollow_steps` in
`crates/sweep/tests/a_body_releases_along_a_pull.rs`.
