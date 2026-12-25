---
id: a-member-of-a-feature-of-each-counts-the-other-members-as-its-material
kind: issue
title: A list of some members of a feature of each member is taken to be made of every member it reads
status: open
opened: 2026-12-25
priority: P3
cost: M
---

Found by the merge of PR 10758 into PR 10573. `F` cuts each member of a pattern `xs` of three (`F[k] = xs[k] − t`), and the product is `[F[1], F[2]] − [b]`. A union of `xs[0]` and `b` is refused: "The result would stand in Assemble, which shapes Subtract, and so shape Place, which it is made of". No `xs[0]` is in what is cut, since `F[0]` is not listed. `[…F less F[0]]` answers the same.

**Cause.** `lists::leads_to` (`crates/viewer/src/lists.rs`) goes from a read of some bodies of a node to what the node reads (`world::made_of`), and not to what those bodies read. `F` reads `xs[k]`, whose members are gathered over every `k` (`world::members_read`), so `F[1]` leads to all of `xs`. The same step says what the product holds (`holding`), so it can choose the place of a result too.

The press is refused with nothing at stake, and nothing is lost.

**Done when** a read of some members leads to what those members read, and a union of `xs[0]` and `b` lands in both spellings.
