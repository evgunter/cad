---
id: a-frames-second-axis-is-read-wider-than-the-one-it-holds-at-an-enclosure
kind: issue
title: At an enclosure a frame's second axis is read as a cross product, several times wider than the one its motion holds
status: open
opened: 2026-12-26
priority: P3
cost: E
---

Found by `cpair/plane-instance-fine-band`. `geom::Frame::v_ref`
(`crates/geom/src/frame.rs`) is `axis × u_ref`, and `Frame::in_plane`,
`Frame::at_local` and a conic's evaluation read it there. The motion a frame
is (`RigidMotion::v`) holds its own second axis. At `Interval`, on a frame
lifted from `f64`, the held axis is about one unit in the last place wide in
each entry, and the cross product was measured at up to five.

`RigidMotion::across` reads a vector's components on the held axis, and the
chart of `curve_pair::InOnePlane` takes it. It made a charted circle 40 m in
radius 24.8 roundings wide where `in_plane` made it 28.

At `f64` the two agree to a rounding and differ in bits, so a change moves
output everywhere a frame is read. The gain is at an enclosure alone.
