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
step's seat and then naming its variable (`RenameVar`). The two routes
end at the same variable, so nothing is out of reach: a caller who wants
the name first has one edit more.

Declared first, a read has no reader, so its order is judged when a step
takes it. The order rule (`crates/editor-core/VARIABLES.md`, VR3) already
asks that at every edit that writes a step.
