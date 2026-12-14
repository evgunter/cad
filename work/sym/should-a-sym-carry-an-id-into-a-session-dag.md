---
id: should-a-sym-carry-an-id-into-a-session-dag
kind: ruling
title: Should Sym carry an id into a session-held DAG, or be represented otherwise (Ev unsure, not urgent)
status: open
opened: 2026-12-10
---


Ev, on PR 8855 (2026-12-10): "i'm still not totally sure about the id-into-DAG thing, but that doesn't need to be resolved now".

Today a `Sym<T>` is a `T` number plus a 128-bit content hash of `(op, child ids, payload)`. A session keeps the nodes in a table by id, and the algebra walks them.

Both designers of fork 8855 argued that the number must stay per value rather than per node: one node is read at several scalars and over several drive leaves. That says where the number lives. It does not settle whether the id-into-a-session-table representation of the recipe is right.

Asked of Ev only when it matters: the next design that leans on the node's identity, or the session's table.
