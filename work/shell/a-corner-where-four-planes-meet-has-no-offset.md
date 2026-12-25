---
id: a-corner-where-four-planes-meet-has-no-offset
kind: issue
title: a corner where four or more planes meet has no offset
status: open
opened: 2026-12-25
priority: P1
cost: H
design: true
---

**An opened cup whose walls lean cannot be shelled again.** Two outer sides
and two square ends meet at each corner of its rim, where a flat rim has two
sides and one end. The door that moves a body's planes finds a corner again
where three moved planes meet, and refuses four or five that do not concur
once moved: "a corner where 5 planes meet has no offset point"
(`crates/topo/src/replace_face.rs`). Reader 2 of PR 10930 tried eight such
bodies. All refuse, and the same cups with a flat rim shell again on main.
By reading, any body whose corner of four planes comes apart under the move
is in the same position.

What should happen there is open. Moving four planes splits the corner into
two corners of three with a short new edge between them, so the answer has a
different topology from the body it started from. Making the rim flat by a
plane cut first should avoid it (not tried).
