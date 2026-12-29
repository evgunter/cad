---
id: main-red-the-kite-moats-digest-and-a-symbolic-member-rows-stack
kind: issue
title: Main red: the kite moat's digest moved again, and a symbolic row of a family's member overflows the default test stack in debug
status: closed
closed: 2026-12-26
pr: 11320
opened: 2026-12-25
priority: P1
cost: E
---

Met by `doors/a-split-of-each-member-is-drawn` on 2026-12-25, in a debug run of related `editor-core` rows. Both fail alike with `crates/editor-core` as main has it at `6cb5361b3e`.

- **`split_pinch_keeps::the_kite_moats_subtract_names_its_edges_where_its_result_stands`** (`crates/editor-core/tests/split_pinch_keeps.rs`): the digest is 426598058748309287 and the row pins 13253610302128117418 (`0xb7ee_4859_61cd_d6aa`). Its last move is in `main-red-the-kite-moats-digest-moved-in-value-at-pr-7411`, closed. Which merge moved it now was not looked for.
- **`a_nodes_result_at_the_symbolic_scalar_is_its_keys::a_reader_of_a_member_reads_that_members_record_and_a_reader_of_the_family_all`** aborts: "has overflowed its stack", at the 2 MB that a test thread has. It passes with `RUST_MIN_STACK` at 3 MB, so it is a deep stack and not a loop. An optimised build was not tried.

**Closes when** both rows pass on main, the digest pinned again only with the reason it moved.

## Closed (GREEN, lane C, PR 11320)

- **The kite moat's digest** is re-cut in GREEN PR 11304, with its two moves traced: BOXFINISH
  PR 10682, then PERF PR 10961. That PR also closes the row that held the digest.
- **The symbolic member row is not red where CI runs it.** It passes in every nightly job of
  12-24 and 12-25 (5 to 9 s), and on main `a3c1da3fa4f` locally with `RUST_MIN_STACK` at 8 MiB.
  That is the stack every CI job sets for its opt-0 test builds (`scripts/rustc-test-crates-opt0.sh`
  says why: opt-0 frames are several times larger). It overflows only on a local opt-0 build at a
  test thread's default 2 MiB, where it needs about 3.
