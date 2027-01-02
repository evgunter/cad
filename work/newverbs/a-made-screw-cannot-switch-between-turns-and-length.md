---
id: a-made-screw-cannot-switch-between-turns-and-length
kind: issue
title: A made screw cannot be switched between its turns and its length
status: open
priority: P1
cost: M
opened: 2027-01-02
---

A new spring in the viewer is written by its turns and a new rod by its
length (`crates/viewer/src/climb.rs`, `start`). Someone who wants a spring
20 mm long has no edit that gets there: the kind of `ScrewExtent`
(`crates/editor-core/src/node.rs`) changes by writing the node again, no
`DocEdit` does it, and the viewer's Properties have a row for the one that
was written and no door to the other.

Until then the screw is deleted and made again. That takes with it, or
leaves waiting, whatever was built on it: a cut that subtracts it, a
placement that holds its axis, a name given to it.

What is wanted is a choice beside that row, which reads the built body's
turns or length as the start of the other, and an edit that keeps the
screw's id, so that what reads the body keeps reading it. A dropped slot's
bindings and names go as another edit's do when a slot leaves a node.
