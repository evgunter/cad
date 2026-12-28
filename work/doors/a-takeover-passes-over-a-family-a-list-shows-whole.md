---
id: a-takeover-passes-over-a-family-a-list-shows-whole
kind: issue
title: Combining a whole pattern that a list in the product shows leaves the pattern drawn and the result outside the product
status: closed
opened: 2026-12-24
priority: P0
branch: doors/lists-keep-their-entries
cost: M
closed: 2026-12-24
pr: 10530
---


Probed on main `0ac14118f` through the session's ops, by a designer
weighing `a-combine-of-a-world-copied-familys-member-leaves-the-copy-drawing-it`
(probe and log on the branch `analysis/design-fork/doors-combine-member`).

`P` is a pattern of three boxes, `B` another box, and a `⊔` in the
product shows `P`. `P ∪ B`, the family read whole:

- all of `P` stays drawn and in the product;
- the result is drawn over it, outside the product.

**Cause.** `assemble_seats` (`crates/viewer/src/session.rs`) matches a
list's single entries only (`Spell::One`). It passes over a family spliced
into the list (`…P`) and a `⊔` written over one family
(`Bodies::Family`), so the takeover finds no entry to re-point.

**Beside it, read and not probed:** `add_blend` takes over the whole
family for an edge of one member. Where the product slot reads the family
directly, the slot would then read the fillet alone, and the other
members would leave the product.

**Closes when** an operation that reads a whole family takes its place in
every list that shows it, spliced or not, and in a product slot that
reads it directly. What a list says when only *some* members were read
is the design question on
`a-combine-of-a-world-copied-familys-member-leaves-the-copy-drawing-it`;
until it is decided such an operation leaves the list as it stands and
never drops a member that it did not read.

## Found by the unit

- **`add_blend` and `add_shell`** did take over the whole family for a feature on one member, where the slot read the family directly. They now take over the one member that they read.
- **The takeover matched a variable, not a body**, so a list or slot reading the body through a source, or a piece of it, was passed over too.
- **A subtract of each member** left the uncut family in the product under its results. Each result takes its member's place now, and so do the two halves of each member split (`a-split-of-each-member-is-not-drawn`). A mirror of each member does not: its images stand beside the members.
- **A combine of bodies in two lists** wrote its result into the first one's list and only dropped the others from theirs. The result now stands in for one of them, the body cut or the first that the product shows, and the others' entries go.
- **A `⊔` united with a body it lists** landed when the `⊔` was picked first and was refused the other way round. Now the body leaves the `⊔`, whose union with it is the same body, and both orders land; where something else reads the `⊔`, both are refused.

One entry is now `lists::Entry`, and what it shows is `lists::shows` (`crates/viewer/src/lists.rs`). The picture, the takeovers and the product's door all ask it, and `lists::Plan` says what each list becomes.
