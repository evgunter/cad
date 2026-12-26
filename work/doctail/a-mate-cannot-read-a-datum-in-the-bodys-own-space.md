---
id: a-mate-cannot-read-a-datum-in-the-bodys-own-space
kind: issue
title: A mate's own side cannot read a datum in the body's space, so a joint that is no feature is read off a corner and slid
status: open
opened: 2026-12-26
priority: P3
cost: M
design: true
---

Found by DEMOS (PR 11609), writing the tour's four-link chain as mates.

A link's joint is the middle of its bar's near end, where the bar has no
vertex, edge or bore. `demos/tour/src/chain.rs` (`joint_frame`) reads a frame
off a corner of the bar, by three written points, and slides it to the
middle. What a user would write is a `Node::Datum` in the bar's own space,
named once and read by every mate.

A mate cannot read it. Its `on` pose has to read the shapes that the
placement copies, and the bar's datum is another node of the same space, so
the door answers `MateFault::NotOnTheCopy` (`crates/editor-core/src/mate.rs`).
That is read off the door's rule, and was not run. Nor can the parent's side
read it as the parent carries it unless `PoseDef::Carried` takes a datum of
the copied body's space, which was not tried.

A datum in the source's space moves with every copy of it, so "the copy's
own" could include the datums of the space that its source is in. Whether it
should is the design question: it makes a construction frame part of what a
body offers to mates.
