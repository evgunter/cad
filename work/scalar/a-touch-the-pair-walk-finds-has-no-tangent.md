---
id: a-touch-the-pair-walk-finds-has-no-tangent
kind: issue
title: A touch that the pair walk finds would be stored with a tangent that is not real
status: open
opened: 2026-12-23
priority: P3
cost: M
---

Every pair that the walk offers is one no reading decided at an angle
(`Root::Beside` for a witness and `Root::Unread` for a stop's polished pair,
`crates/geom-brep/src/curve_pair/walk.rs:1192` and `:598`). At a touch such
a pair has no tangent (`crates/geom-brep/src/curve_pair/tangent.rs`,
`at_an_angle`): one that is not real is handed on, where a closed form's
touch has the contact's.

`meet` hands no such pair out today, as far as was tried: a spline that
touches a line or a conic refuses, by `curve_pair_meet_stretch` or by the
walk's budget. So the gap opens when the walk learns to answer a touch.

Settled when the walk reads a touch as a contact, its normal and the
curves' differing curvature decided there, or when it is ruled that a
walked touch has no tangent.
