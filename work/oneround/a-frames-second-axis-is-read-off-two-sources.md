---
id: a-frames-second-axis-is-read-off-two-sources
kind: issue
title: "A frame's second axis has two sources: RigidMotion stores v while every Frame and Conic reader re-crosses axis × u_ref"
status: open
opened: 2026-12-12
priority: P2
refs: [9006]
---

`geom::Frame::v_ref()` re-crosses `axis × u_ref` on every read, while
the `geom_core::RigidMotion` a frame holds stores `v`. The rotation a
frame means is the polar factor of `[u v w]` with the stored `v`
(`a-stored-frame-is-read-as-its-rotation-and-nothing-measures-its-defect`),
but every `Frame` and `Conic` reader evaluates `[u, w × u, w]`: two
sources for one axis.

Measured (frame-rotation lane, 2026-12-12, after PR 9006's squaring):
on 64 frames squared from random stated pairs (`Frame::new`) the two are
bit-equal; on 4,096 frames composed of random turns
(`Frame::moved`, 64 chains of 64) they differ on 4,085, by up to 30.2u.
A designer measured the re-crossed axis about four times the stored
one's width at `Interval`. Reading the stored `v` would move the last
bits of nearly every composed frame's readings (every `Frame::v_ref`,
`radial`, `in_plane`, `at_local` and conic evaluation), so it is not a
drive-by: owed a unit that switches the readers to the stored axis and
re-baselines what moves, or a decision that `v` is not stored.
