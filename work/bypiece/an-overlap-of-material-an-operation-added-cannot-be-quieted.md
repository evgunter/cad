---
id: an-overlap-of-material-an-operation-added-cannot-be-quieted
kind: issue
title: An overlap made by material that a fillet added is always loud: a Gap over it quiets nothing, and at severity Error it does not refuse
status: open
opened: 2026-12-25
priority: P2
cost: M
---

## Finding

A fillet whose added material reaches another piece of an assembly has an
interference finding of its own (`Overlap::Added`,
`crates/editor-core/src/checks/at_rest.rs`). It names the face the fillet made
and the face it reaches, and it carries no assertion: the check intersects two
copies to find the region an overlap fills, and here both pieces are one
operation's output. So a person who means the fillet to bite into the
neighbour can say so nowhere, and since nothing could quiet the finding, no
severity refuses it either.

Pinned loud in `crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`,
`a_fillet_reaching_another_piece_builds_with_a_finding_of_its_own`.

## Owed

The region is read between the two pieces of the one output, less what the
operand's pieces already shared, and the quieting rule reads a `Gap` between
two faces of that output against it.
