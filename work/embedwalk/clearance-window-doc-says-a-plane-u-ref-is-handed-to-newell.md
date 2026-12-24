---
id: clearance-window-doc-says-a-plane-u-ref-is-handed-to-newell
kind: issue
title: window_of's doc says a plane's u_ref is the direction its construction handed newell_plane, which no sweep plane is minted by
status: open
opened: 2026-12-24
priority: P4
cost: C
---


Found by LATHE's `lathe/extrude-cap-is-the-frames-plane` sweep for planes
fitted to vertices a sweep placed.

`window_of`'s doc in `crates/topo/src/clearance.rs` says: "a plane's
`u_ref` is the in-plane direction its construction handed
`newell_plane` (a swept segment, the sketch's `x` axis), read as
stored." Since PR 6972 no sweep plane is minted by `newell_plane`: a cap
is its station's frame (`sweep::swept::cap_plane`) and a line wall the
frame turned onto its segment (`sweep::extrude::side_surface`), so the
`u_ref` is the frame's first axis or the segment's direction, minted by
the frame. The sentence's point (the carrier is read in its stored
chart) stands; only the parenthesis names a mint that is gone.

**Done when** the sentence says the plane's `u_ref` is its stored first
axis, whoever minted it, without naming `newell_plane`. A comment edit;
no behaviour moves.
