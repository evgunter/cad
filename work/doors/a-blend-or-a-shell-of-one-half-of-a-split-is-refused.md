---
id: a-blend-or-a-shell-of-one-half-of-a-split-is-refused
kind: issue
title: A fillet, a chamfer or a shell of one picked half of a split is refused: the op names the split and not the half
status: open
opened: 2026-12-25
priority: P2
cost: E
---

Found in the app while drawing a split of each member (`a-split-of-each-member-is-not-drawn`). A half of a split is picked, and the shell tool says "a sealed hollow of body 4 of Split". Its commit answers "Split is not a body in this document". It is so for a split of one body too, which main draws.

**Cause.** `SessionOp::AddShell` and `AddBlend` hold their target as a node (`DocSession::add_shell` and `add_blend`, `crates/viewer/src/session.rs`). A split alone is no body, and the tools' own target knows the half (`shelltool`'s and `blend`'s `DrawnBody`). The boolean, split, mirror and pattern tools hold a read, and take a half.

`work/ux/a-tool-outside-the-combine-menu-offers-a-commit-the-door-refuses.md` is about the offer: that the refusal is said before the press. This row is about the press.

**Closes when** a fillet, a chamfer and a shell of a picked half land on that half, of a split of one body and of one member of a family, with a row for each.
