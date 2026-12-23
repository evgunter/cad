---
id: separations-apart-reads-a-refused-containment-as-not-apart-and-says-nothing-of-it
kind: issue
title: Separation's all_out reads a refused containment as not outside, and the pair it leaves uncleared does not say a reading refused
status: open
opened: 2026-12-23
priority: P3
cost: E
refs: [a-scheduled-ray-set-aside-over-a-box-leaves-its-steps-on-the-record]
---

`topo::separation::all_out` asks `point_in_solid_faces` of each point and
reads anything but `Ok(Out)` as "no". The answer is safe: the pair is
only left uncleared. But an `Err` and a point truly inside read alike, so
`Separation::apart`'s `Err(pair)` cannot say that a reading refused, nor
which.

An undecided walk still leaves one escalation on the record
(`topo::ray_walk::walk`), so a leaf bisects. A walk that every ray
grazed, or that refused the query, leaves none.

Found by PR 9850's review. Not fixed there: the pair's error carries only
the pair, so saying it means a second arm on it. (BOXFINISH solid-rays
lane, 2026-12-23)
