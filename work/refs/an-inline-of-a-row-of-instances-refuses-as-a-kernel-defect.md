---
id: an-inline-of-a-row-of-instances-refuses-as-a-kernel-defect
kind: issue
title: an inline of an instance that an index repeats refuses as a kernel defect where anything reads one of its copies
status: closed
opened: 2027-01-02
closed: 2027-01-02
pr: 12546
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

## Closed

The binder that yields the instance's copies yields the new placement's, before
its readers are written again. A name that the instance's copy gave of one of its
members (a face of a union over `c[1]`, or of a copy of it) was left at the
deleted instance, and is now the placement's.

Test: `a_refactor_carries_every_pick::a_repeated_instance_is_inlined_with_every_reader_of_a_copy`.

An instance that an index repeats, of a part whose product is itself a family,
still refuses:
[an-inline-of-a-repeated-instance-of-a-family-refuses-as-a-kernel-defect](an-inline-of-a-repeated-instance-of-a-family-refuses-as-a-kernel-defect.md).
