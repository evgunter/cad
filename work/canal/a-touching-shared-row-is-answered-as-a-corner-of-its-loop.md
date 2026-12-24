---
id: a-touching-shared-row-is-answered-as-a-corner-of-its-loop
kind: issue
title: A shared row along which its two walls touch is answered as a corner of its loop
status: open
opened: 2026-12-24
---

Found while sweeping the readers of an edge's contact class for
[a-fitted-bands-contact-is-read-from-its-description](a-fitted-bands-contact-is-read-from-its-description.md).
Read from the code, not reproduced on a body.

`crates/topo/src/loop_joints.rs`'s `wedge_of` answers any `Intersection` edge
but a band's row as `(Corner, Stored)`. A shared row
(`geom_brep::Structural::SharedRow`) is an `Intersection` whose two walls may
touch along it: the section where two bands of one blend continue each other
is one. Its class is not stored in its description, so the loop joint should
be the fold's, as a band's row's is.
