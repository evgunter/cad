---
id: a-block-over-an-outer-index-keeps-its-inner-index
kind: issue
title: A block over a binder's outer index whose body reads the inner index leaves the profile a family over the inner index alone
status: open
opened: 2026-12-06
cost: M
priority: P2
---


A block takes its index whole: `Reach::of_node` (`repetition.rs`, the
`Node::Profile` arm) removes the block's index from what each row
inside the block reaches, and keeps the rest. Take a binder
`{k in 0..n, j in 0..m(k)}` and a profile holding `each k { circle(c(j), r) }`.
The body's read of `j` reaches `{j, k}`, because `Reach::of_var`
follows `j`'s definition reads to `k`. Removing `k` leaves `{j}`, and
`Reach::order` admits a one-index chain, so the profile is a family over
`j` without its outer index `k`.

When `m` does not read `k`, that family is coherent: at each `j`, the
plate's `n` holes all read `j`. When `m` reads `k`, `j`'s members are
listed per `k`, and the profile asks for them with `k` unbound.
`Doc::block_fault` does not catch this either: its stray check asks only
whether a row reaches a block's index from outside the block.

Found in review of PR 8576 (R2). No test drives it yet. The open
question is whether the block's whole-taking should drop `k` alone or
also every index of `k`'s binder past it. The latter makes the body's
read of `j` a stray read inside the block, which the door would then
refuse.

**2026-12-24, tracker clean-up.** Banded P2, cost M: an incoherent family may be admitted; no test drives it yet.
