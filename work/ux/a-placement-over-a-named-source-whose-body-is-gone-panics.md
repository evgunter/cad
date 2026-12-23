---
id: a-placement-over-a-named-source-whose-body-is-gone-panics
kind: issue
title: Placing a named source whose body was deleted panics
status: open
opened: 2026-12-23
priority: P2
pr: 10194
cost: E
branch: ux/deleted-body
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

The check that every door reading an operand shares (`check_read`) asks
it too, so a placement, a re-pointed slot and a union's member all refuse
by name (`EditError::SourceBodyGone`), and the row says
`bracket = a deleted node`.
