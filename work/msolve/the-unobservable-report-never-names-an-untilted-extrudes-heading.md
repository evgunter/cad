---
id: the-unobservable-report-never-names-an-untilted-extrudes-heading
kind: issue
title: INTENT-STAGE3 §1 says an extrude's heading at tilt 0 is reported unobservable; the report has no such arm
status: open
opened: 2026-12-02
priority: P3
cost: E
---


Found by `formwords/unobservable-over-the-box`.

`docs/INTENT-STAGE3-SPEC.md` §1 (near line 139) says: "a slanted
extrude [reads] a `heading: Angle` about the profile's normal and a
`tilt: Angle` from it, in `[0, turn/4)` (at tilt `0` the heading is
reported unobservable)".

The report (`crates/editor-core/src/mate/unobservable.rs`, `pub fn
unobservable`) names exactly two shapes:
- a pose move (`PoseDef::Slide` or `PoseDef::Spin`) that its pose's
  symmetry absorbs;
- a spin value about a line its placed copy is round about.

Nothing reads an extrude's heading or tilt. So at tilt 0 a written
heading moves nothing and is not reported.

Either add the arm, which is decided exactly, since a tilt of exactly 0
is the written value, or change the spec's sentence to match.
