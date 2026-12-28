---
id: a-reference-to-a-wall-that-went-is-offered-nothing
kind: issue
title: A reference to a loft wall that an edit took away is refused, and offered none of the walls now on its pieces
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by LOFTMATCH (PR 10979).

A value edit can change which pieces of a loft's sections pair. Two
parallel sides that stop being parallel turn one flat wall into two
triangles, and the wall's name goes (`crates/editor-core/src/names/README.md`,
N1, "A wrapped loft's struts"). A reference to it resolves
`ResolveError::Vanished`, as it should, and `ResolutionFailure::offers` is
empty: the resolver offers only a cut piece's undivided whole and what a
merge holds (`crates/editor-core/src/resolve/mod.rs`, steps 3 and 5 of
`resolve_impl`). So the author is told what went and not what is there.

It is so for every loft match, not only `wrap`.
`sides_that_stop_facing_alike_part_by_name`
(`crates/editor-core/tests/a_documents_loft_holds_its_match.rs`) holds the
refusal.

Wanted: the names in the same loft whose `LoftWall` shares a piece with the
one that went are offered for an explicit `Rebind`, and never bound.
