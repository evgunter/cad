---
id: inlining-an-instance-in-a-binder-refuses-a-reader-of-one-copy
kind: issue
title: Inlining a part instance placed once per index refuses where something reads one of the copies, and calls it a kernel defect
status: open
opened: 2026-12-26
priority: P2
cost: M
---

An instance of a part inside a binder, `{k: instantiate(part, slid by 10·k)}`,
yields a family of copies `I`. A union that reads `I[1]`, or a cut whose `from`
is `I[1]`, is accepted. `inline` of the instance refuses: "an edit refused:
Union ...'s member 1 reads ..., which is a body, where it takes a list of
bodies. There is no way through: this is a kernel defect; report it". Nothing
is changed.

By reading, `inline` (`crates/editor-core/src/refactor.rs`) yields the new
placement only where the part's own product is a family (`yielding`), and not
where the instance itself stood in a binder. So the new placement reads `k`
and is no family to its readers, and the re-pointed read's index has nothing
to pick from. The index itself is carried.

Found by a throwaway probe while fixing PR 11540's review.

**Done when** the inline of such an instance leaves a reader of `I[1]` reading
member 1 of the new placement's copies.
