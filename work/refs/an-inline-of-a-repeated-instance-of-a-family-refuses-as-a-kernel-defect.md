---
id: an-inline-of-a-repeated-instance-of-a-family-refuses-as-a-kernel-defect
kind: issue
title: an inline of an instance that an index repeats, of a part whose product is itself a family, refuses as a kernel defect
status: open
opened: 2027-01-02
priority: P2
cost: M
---

Found while fixing
[an-inline-of-a-row-of-instances-refuses-as-a-kernel-defect](an-inline-of-a-row-of-instances-refuses-as-a-kernel-defect.md)
(2027-01-02, by a probe). The part's product is a family `w` over an index `j`. An
instance of the part is repeated by an index `k` of the document. The document
evaluates, and an inline of the instance refuses, read by anything or by nothing:
"Place … reads the indices k and j, which are of two binders, and a reader
repeats inside one binder. There is no way through: this is a kernel defect;
report it."

The document is unchanged, but the recourse is false: the recipe is sound.

`inline` (`crates/editor-core/src/refactor.rs`, `yielding(spliced)`) places the
product member by member, by the part's binder, and the instance's constraints
read the document's. One copy `c[1]` of the instance is then no one member of the
new placement but the row of them at `k = 1`, which a reader that takes one body
cannot read.

**Wanted:** the inline says so in a refusal of its own, before its first edit, or
the part's binder is nested in the document's and each reader of `c[1]` that
takes a list reads the row. For the second, a reader's key of `k` has to become a
row's key of the nested binder, by the index each count is of
(`DESIGN.md` `[repetition.keys]`, PR 11510).
