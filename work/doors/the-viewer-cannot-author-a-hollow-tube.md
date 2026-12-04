---
id: the-viewer-cannot-author-a-hollow-tube
kind: issue
title: viewer: a hollow tube (Node::HollowTube) has no create path
status: open
opened: 2026-12-04
priority: P1
cost: M
parent: the-viewer-cannot-author-a-loft-tube-shell-or-sweep
---


Split off `the-viewer-cannot-author-a-loft-tube-shell-or-sweep` (2026-12-04).

**The node.** `Node::HollowTube { major_radius, window, minor_radius, wall }`
(`crates/editor-core/src/node.rs`, `Node::HollowTube`): `Node::Tube`'s
sibling with a wall, a different node kind rather than an optional
argument (RECIPE-DOORS D4 as revised). Bound in Python as
`Node.hollow_tube` (`crates/pncad-py/src/py/doc.rs`, `fn hollow_tube`).

**Inputs.** The tube's slots plus `SlotId::TubeWall`, and the same
structural window choice. It reads no other node, so the viewer
already holds every input. The wall's three verdicts (positive, a
bore, a realized gap) are the kernel's at evaluation, not the door's.

**What is missing.** Only the viewer, exactly as for
`the-viewer-cannot-author-a-tube`, whose create control it shares:
one more `SessionOp` (or one op over both kinds) and one more choice at
the tube's create gesture.
