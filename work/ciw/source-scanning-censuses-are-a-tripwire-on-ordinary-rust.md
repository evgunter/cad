---
id: source-scanning-censuses-are-a-tripwire-on-ordinary-rust
kind: issue
title: docm5_subject's gather count reads a declaration named product as a call, and reds correct code
status: open
opened: 2026-09-04
priority: P4
cost: E
---

## What remains (cut 2026-12-24, tracker clean-up)

`gathers_in` (`crates/editor-core/tests/docm5_subject.rs`) counts the lines
of `crates/editor-core/src/checks.rs` that hold `" product("` and asserts
one. It cannot tell a call from a declaration, so any `fn product(` in that
file reds the row with "one gather call in the registry's source", which
accuses correct code. It did so to PR 2344's lane, which renamed its method
to pass, and its neighbour `nothing_clones_or_shares_the_product` did the
like to PR 3794's, on a prefix of a longer type name.

What closes it: count calls and not declarations, or hold the rule by a
type or a gate (`census-source-reading-tests-leave-the-slow-set` has the
other source-reading tests). Failing either, a message that names the rule
and says that the reader may be the one that is wrong.

The row's first instance is gone: `bounds_census.rs` is deleted, and the
shared `test_utils::source::angle_end` reads the signature that tripped it.
