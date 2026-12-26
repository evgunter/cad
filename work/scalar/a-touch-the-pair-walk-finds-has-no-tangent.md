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

`meet` handed such pairs out until PR 10371. Two splines that touch across
planes, `y = kx²/2` and `z = kx²/2` at the origin, were answered at radii
`1/k` of 32, 100 and 320 times the band's zero, at ε = 1e-6, 1e-9 and 1e-12
alike, two readings of the one touch up to `1.1`, `3.5` and `7.4` zeros apart
(two operand orders at the first two, two pairs of spans at the last). (The
earlier reading here, that none was handed out, had tried a spline against a
line or a conic, which refuses by `MeetRead::Stretch` or by the walk's
budget.) Since that PR a meeting at no proved angle is answered only where
its closest pair is proved within the band
(`crates/geom-brep/src/curve_pair/walk.rs`, `placed`), which no touch's arc
is, so these refuse on `PolishRead::Placed`. So the gap opens when the
walk learns to answer a touch.

Settled when the walk reads a touch as a contact, its normal and the
curves' differing curvature decided there, or when it is ruled that a
walked touch has no tangent.
