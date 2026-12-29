---
id: a-cut-of-a-union-of-one-list-names-nothing-as-the-union-does
kind: issue
title: A cut of a union whose one member is a list keeps none of the union's names
status: open
priority: P2
opened: 2026-12-29
---

Met by PERF while it named the pieces of a boolean, and run there
(2026-12-29). Let `u` be a union whose one member is a list, `⊔(plate, copy)`.
Cut `u` by a bar. Of the 52 names that `u` has, the cut keeps none: its names
of the plates are the list's, `[list: From { read, of }]`, and not the
union's, `[u: From { list, .. }]`. So a selection on `u` refuses past the cut,
against N1 ("an operation keeps the names it passed through"). It is loud. An
intersect of one list keeps all 52.

A union of one body is that body, and carries its pieces as they are
(`eval::wire::lone_member`), while its own table is keyed by its read. So the
pieces are spelled as the list's, and a cut, which goes down to them, does not
know of the union. The intersect distributes, and names each piece itself.

**Wanted:** what a value's pieces are called is what its own table calls them,
at every operation that hands pieces on.
