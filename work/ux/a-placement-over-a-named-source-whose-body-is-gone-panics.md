---
id: a-placement-over-a-named-source-whose-body-is-gone-panics
kind: issue
title: Placing a named source whose body was deleted panics
status: closed
opened: 2026-12-23
priority: P2
pr: 10194
cost: E
branch: ux/deleted-body
closed: 2026-12-23
---


## Finding

Name a source of a body (`bracket = B`), delete the body with the
document's own delete, and place `bracket`: the insert panics
(`crates/editor-core/src/edit.rs`, `insert_into`, "a node whose inputs
are live has a signature"). The delete leaves the source to its readers,
live and reading nothing (VARIABLES VR7). The door asks only whether the
source is live, and `Doc::signature_of` then asks the kind of what the
source reads, down its definitions, where nothing is.

An API caller reaches it. A person in the app does not: Place seats a
body picked in the picture or the graph, or a source of one, and a
source whose body is gone has neither. So it is P2.

The app says such a source's row as `bracket = an unnamed variable`,
which does not tell the person that the body was deleted.

## Fix

The insert refuses by name (`EditError::SourceBodyGone`) where the node
has no kind to give what it makes. Every other edit over such a source is
accepted as before, since a delete can leave the same state standing, and
evaluation says what is gone, by the source's name. The row says
`bracket = a deleted node`.

## Closed (2026-12-23)

PR 10194. The insert refuses by name, and the row and the failure say that the body was deleted.
