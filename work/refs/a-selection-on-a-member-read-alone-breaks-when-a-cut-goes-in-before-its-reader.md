---
id: a-selection-on-a-member-read-alone-breaks-when-a-cut-goes-in-before-its-reader
kind: issue
title: A fillet on one member of a family loses its edge when a cut is put between them
status: open
opened: 2026-12-24
priority: P2
cost: M
---

**What happens** (run on main `ddbcec5b843`, 2026-12-24): a fillet of an
edge of `row[0]`, by its source's name, builds. Put a cut of `row[0]`
between them, and the same name refuses on the cut's result, where the edge
is `Member { at: 0, of }`. The cut touches the edge nowhere.

**Why.** A member read alone answers with its source's names, unqualified,
and an operation that carries it on writes `Member`
(`crates/editor-core/REFERENCES.md`, DM3). So the name depends on whether an
operation stands between, which N1 in
`crates/editor-core/src/names/README.md` forbids.

**What stands in the way of the plain answer** ("a member always carries
`Member`"): inside a binder the index is a variable and no value, so there is
no key to write. It needs a design of its own.

**Done when** the fillet holds over an inserted cut, inside a binder and out.
