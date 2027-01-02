---
id: an-edges-on-by-lying-assumes-its-own-faces-are-elsewhere
kind: issue
title: An edge read On a face because it lies there relies on its own faces being on other surfaces, and the reading does not check it
status: closed
opened: 2026-12-24
priority: P1
cost: E
branch: topo/departure-every-kind
closed: 2026-12-26
---

Found by the review of PR 10351.

## What

An edge that lies in a face is on it "where each of its own faces is
decided to be on another surface" (`crates/topo/README.md`). Where one is
not, the question is whether the two faces are one surface, and the glue
door answers that.

`boolean::sectors::side_read` reads `On` from the edge's departure and
does not check that condition. It rests on another reading: the edge's own
face and the face it lies in are a pair of the same vertex search, and
that pair refuses where the two are undecided.
`edge_on_carrier_rows::an_edge_of_a_face_undecided_against_the_plane_refuses`
shows it for two planes at one tilt and in one operand order. Nothing
shows it for a curved face, and nothing in the code ties the two together.

No wrong body is known: over 684 exact and 48 fitted Booleans the review
found the answers unchanged.

## Done when

The reading asks the condition itself, or rows show the pair refusing in
both operand orders and with a curved own face, and the code says which
reading holds it.
