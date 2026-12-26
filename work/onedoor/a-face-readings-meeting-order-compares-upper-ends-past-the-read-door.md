---
id: a-face-readings-meeting-order-compares-upper-ends-past-the-read-door
kind: issue
title: face_reading orders two inside meetings by comparing their parameters' upper ends, a decision outside the read door
status: open
priority: P2
opened: 2026-12-13
---

`crates/topo/src/boolean/face_reading.rs:237-243` orders two inside
meetings along a span by `tb.hi() < ta.hi()` (or `ta.hi() < tb.hi()`),
the upper ends of their parameters' enclosures, inside `Place::decide`.
At `Sym<Interval>` over a box that is a decision taken on the value
channel's bracket, past the read door (ERROR-DESIGN E12;
`crates/geom-core/src/sym/read.rs`), and unlogged: two meetings whose
parameters' enclosures overlap are ordered by which upper end is
larger, whatever their reals do over the box.

Found by the read door's review (PR 8459); it predates the door. The
fix reads the order as a margin (`tb − ta`) through `Decide::sign_within`,
or names why an upper-end order is the reading this site wants.
(BOXFINISH read-door lane)

## Read 2026-12-26 (nothing run)

The comparison is still there, now spelled `certified_hi(ta) < certified_hi(tb)`
in the closure `after` of `face_reading.rs`, still inside `Place::decide`.
Which pairs reach it: only a cone's apex against each meeting already found.
`after` is called once, as `after(&apex, m)`, in the arm that inserts the
pose's singular point, and both must be `OnSpan::Inside`. The other meetings
keep the order they arrive in.
A refused enclosure makes `certified_hi` `NaN`, so the comparison is false and
the apex is placed after that meeting with nothing refused.
`after` returns `bool`, so a decided order needs it, and the insertion loop, to
carry a refusal.
