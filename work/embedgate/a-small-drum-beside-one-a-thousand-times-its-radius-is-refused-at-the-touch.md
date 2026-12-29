---
id: a-small-drum-beside-one-a-thousand-times-its-radius-is-refused-at-the-touch
kind: issue
title: A small drum standing beside a drum a thousand times its radius, on one plane, is refused at the touch
status: open
opened: 2026-12-24
priority: P2
---

## Finding

Two drums, the second standing on the plane of the first's top and beside it, their two rims in that plane tangent 0.3 rad round the first's rim from its vertex (`two_rims_of_one_plane` in `crates/topo/src/record_ties.rs`). With the first of radius 1 and the second of 1000 the body is embedded, in 0.7 to 1.3 s. With the first of radius 1000 and the second of 1 it refuses `Uncertified`, `Departure`, at the touch, in 1.5 s.

The body is valid. The pair named is the first drum's top (`FaceKey(3v1)`) and a face of the second that is not its floor (`FaceKey(5v1)`): a plane against, as read off the keys and not traced, the small drum's wall. So it is not the pair read off a surface between the two rims (`rims_parted`), which parts the two faces of the plane.

Found by the review of PR 10468, which found the other order refused as well. That one the PR's last change parts.
