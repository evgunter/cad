---
id: an-edge-on-a-faces-boundary-at-three-sampled-points-is-taken-as-out-of-the-face
kind: issue
title: An edge whose piece touches a face's boundary at its middle and both quarter points is taken as out of the face, though the face may hold it between them
status: open
opened: 2026-12-26
priority: P3
---


Found by the third review of PR 10944, at unit level.

## What

`boolean/slit.rs`, `holding`, reads whether an edge lies in a face at the
middle of each piece of it, and at the two quarter points where the middle
lies on the face's boundary. Three points on the boundary are taken for an
edge running along it.

In the fixture of `middle_on_the_boundary`, give the prism's outline three
notches whose tips touch the ridge at `x` = 1, 2 and 3: the ridge's middle
and both its quarter points. The face holds the ridge between them, both the
wedge's faces go into the prism, and `holding` answers `Ok(None)`. With the
two outer notches 0.1 off the ridge it refuses `Unrecorded`.

A piece whose middle reads outside the face is likewise taken as wholly
outside it.

No whole body is known to reach either. The records must miss every one of
the touches, and on plane faces a vertex touching an edge gets one.

## Done when

The answer comes from where the piece meets the face's boundary, and not from
sampled points.
