---
id: the-sphere-extent-scan-drops-a-refused-section-verdict-where-its-circle-reads-out
kind: issue
title: The sphere extent scan drops a section-pair refusal where its own circle read answers Out
status: open
opened: 2026-12-20
priority: P2
cost: M
---


## The finding

Found by the replay switch's delta review (PR 9610), at every scalar;
not that PR's defect.

`topo/src/boolean/ops.rs` `sphere_faces_apart` walks the section
certificate over a sphere face's pairs with `yf` (`walk_pairs`) and
collects each pair's refusal (`verdict.err()`). `sphere_extent_scan`, on
a plane `yf` the ball crosses (`NonzeroSign::Positive`), takes the first
of them as `held` and reads the section circle against the face
(`contfp`). Where that read answers `FaceContainment::Out` ("the circle
misses this face"), the scan goes on with `held` unread: a pair the
certificate refused is passed on the scan's own closed-form read, and
the refusal is dropped.

## Asks

Say whether the circle read's `Out` decides everything the refused
section pair asked (then the drop is sound and wants a sentence at the
site naming why), or carry `held` to the scan's result as its refusal
where it does not. A row with a sphere whose section pair refuses while
its circle misses the face.
