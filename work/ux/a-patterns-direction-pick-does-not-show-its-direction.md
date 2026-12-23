---
id: a-patterns-direction-pick-does-not-show-its-direction
kind: issue
title: the pattern tool lights a picked edge or face but not the direction or axis it takes of it
status: dispatched
opened: 2026-12-22
priority: P2
cost: E
branch: ux/foot-captions
---


## Finding

Found sweeping for siblings of `a-coaxial-mate-has-no-visible-path`. A
pattern's direction or axis can be read off a picked edge or face
(`DocSession::picked_heading`, `crates/viewer/src/session.rs`): an edge's
line or axis, a flat face's normal, a round face's axis. The picture
lights the picked entity and says nothing of which of those was taken.
On a ring or an elbow the axis is the whole bend's, standing clear of
the face, as it is for a mate.

## Fix

Draw it as a mate row's is, before the click and while the seat holds
it: `marks::given` of the picked entity, `Gives::Direction` for a row
and `Gives::Axis` for a circle. The pattern tool has no list of pairs
today; `marks::Paired` takes any.
