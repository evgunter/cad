---
id: a-reflex-corners-turned-rays-read-at-the-lesser-bound
kind: issue
title: A corner past half a turn reads its quarter, half and three-quarter rays at the lesser of its two bounds' reaches
status: open
opened: 2026-12-11
priority: P3
cost: M
---


Filed from the open points of `the-links-cone-takes-the-departure-record` (PR 8333). `link::corner_fan` mints a reflex corner's turned rays with `Dir::corner_turned` (`crates/topo/src/link/dir.rs`): the unit at the lesser of the corner's two bounds' extents. A half or whole tangent plane reads its directions at the face's reach (`Dir::on_face`), and a drawn direction at its wedge's far side; a reflex corner's turned rays are neither, so a corner with one short edge reads those rays, and every cut between two of them, at the short edge: the first round's short-edge class, open for a wedge past half a turn. Its measurement is in PR 8333's body (the reflex-corner sweep). Wanted: the turned rays' extent as the face's reach in those directions (the face is the region past the bounds), or a ruling that the lesser bound is the reading, with the measured class.

**The walk's dividers read the same way** (from the Boolean's cones unit, `the-booleans-cones-take-the-direction-picture`). `star::walk`'s `Orbit::corner` gives each divider of a corner read at or past half a turn the lesser of its two bounds' reaches (`crates/topo/src/star/walk.rs`, `Divider::reach`): a reflex corner's bisector, a whole turn's quarters, and a corner whose two edges run straight on, which a band reads as half a turn on either side (just under it included; the corner was decided straight at its arm, so its divider is read as a half-turn's). A divider is no edge and the face past it runs as far as the face does, so the same question applies: the face's reach in the divider's direction, or a ruling that the lesser bound is the reading.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
