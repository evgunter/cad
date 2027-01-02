---
id: a-declared-point-cannot-be-a-read-of-a-piece
kind: issue
title: A named point can be declared by its coordinates only, and not as a read of a piece
status: open
opened: 2026-12-26
parent: a-profile-cannot-refer-to-its-own-earlier-parts
priority: P3
---

`VarDecl::Point2` takes two formulas (`crates/editor-core/src/var.rs:906`,
the `VarDecl` enum), so `DeclareVar` cannot say `Pose2Def::Centre` or
`Vertex`. A point that reads a piece is named by writing the read at a
step's seat and then naming its variable (`RenameVar`). `DefineVar`
takes the same enum, so a point that already has a name and its readers
cannot be turned into a read: the read has to go to one reader's seat
under a new variable, and the other readers be moved to it one by one.

Declared first, a read has no reader, so its order is judged when a step
takes it. The order rule (`crates/editor-core/VARIABLES.md`, VR3) already
asks that at every edit that writes a step.
