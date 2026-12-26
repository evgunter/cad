---
id: a-cuts-wall-inside-one-part-is-named-for-every-part-of-the-tools-wall
kind: issue
title: A wall of a cut that lies inside one part of its tool is named Merged of every part whose face the united tool's wall held
status: open
opened: 2026-12-26
priority: P1
cost: M
---

## What a user meets

Two equal blocks stand one on the other (±0.3 × ±0.3, z 0..0.2 and 0.2..0.4), put
together as an `Assemble` and cut from the block 0..0.5 × 0..0.5 × 0.2..0.3. The cut
holds nothing of the lower block. Each of the two walls is named `Merged` of the two
blocks' sides all the same, in every order of the parts. With a third block on top the
name lists all three.

`main` does the same (read at `5b8834ce22`).

P1: a boolean's face is named "for the operand faces whose area it holds, read off the
finished body" (`crates/editor-core/src/names/README.md`). A name that lists a part the
wall holds nothing of changes when that part is edited or taken away.

## Why

Not traced. The united tool's wall holds the sides of all its parts, and the cut keeps a
piece of that wall. `crates/topo/src/boolean/material.rs` reads the cut's faces back to
the tool's by what the united wall held (`held_by`), which says nothing of the piece.

An edge is read by where it lies (`crates/editor-core/src/names/tool_edges.rs`), so the
edge between two such walls is named for the one part. Its faces hold more than they
should, which the reading allows for: it asks for the edge's line as well.

Not the fault of `a-cell-merged-of-several-is-named-whole-where-one-of-them-is-meant`,
which is about a refusal's site and a record's points, on faces that do hold all they
list.

## Done when

The wall is named for the upper block alone. That changes names which every order agrees
on today, so say which.
