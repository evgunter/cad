---
id: an-inline-of-a-row-of-instances-refuses-as-a-kernel-defect
kind: issue
title: an inline of an instance that an index repeats refuses as a kernel defect where anything reads one of its copies
status: open
opened: 2027-01-02
priority: P1
cost: E
---

Found on PR 11500's branch (2027-01-02), by a probe. An instance is repeated by an
index `k` in its own constraints, `k` yields its copies, and a union reads
`c[1]` and `c[0]`. The document evaluates. An inline of the instance refuses:
"Union's member 1 reads #201, which is a body, where it takes a list of bodies.
There is no way through: this is a kernel defect; report it."

Main does the same, run there on 2027-01-02. Any reader of one of the copies
refuses: a union, an assembly, a placement, a measure, a named source, or a pick
of a placement of it, whether the part's product is a list or one body. With no
reader the inline succeeds.

`inline` (`crates/editor-core/src/refactor.rs`)
makes the new placement's copy a family only where the part's product is one
(`yielding(spliced)`), and not where a binder of the document yields the
instance's own copy. The caller's document is unchanged.

**Wanted:** the binder that yields the instance's copy yields the new
placement's, before its readers are written again.
