---
id: a-left-out-key-re-points-when-its-family-changes-shape-while-unresolved
kind: issue
title: A left-out member's key silently names a row after its family is deleted and redefined with another nesting
status: closed
opened: 2026-12-26
priority: P0
cost: H
closed: 2026-12-26
branch: reads/keys-by-index
---

Found by a designer of the stale-reads fork (2026-12-26), by a run on
main at `c10d6c7bd0`. (REFS orchestrator)

**What happens.** `u` is a variable that reads the copies of a pattern
over `m`, and `union([…u less u[1]])` holds copies 0 and 2.

1. Delete the node that `u` reads. `u` is unresolved.
2. Redefine `u` as a 3 × 2 grid over `(i, j)`. The edit lands and its
   report is empty.
3. The document saves and builds. The union holds (0,0), (0,1), (2,0)
   and (2,1).

The key that left out *member* 1 now leaves out *row* 1, and nobody is
told. The same redefinition without step 1 is refused.

**Why.** A stored key is a list of numbers, and in a list a key shorter
than its family's is a row (`Spell::All`, `key_covers`). `check_left_out`
compares the family's rank before the edit and after it, and has nothing
to compare where the family was unresolved in between. So no check of
one edit can see this.

**The cure** waits for the fork on
`a-rank-change-leaves-readers-unsaveable`: whether a stored key says
which index each of its numbers is for.

**A plain member read does it too** (another designer's run, same
commit), and there the family stays put. The binder is
`{k in 0..3, j in 0..3}`, `xs` slides by `2·k`, and `assemble([xs[2, 1]])`
reads the copy at x = 4.

1. Make `j` a binder of its own. The read no longer fits, evaluation
   refuses `MemberOutOfRange`, and the edit reports nothing.
2. Nest `k` within `j`. The document saves and builds, with the copy at
   x = 2: the key now says `j = 2, k = 1`.

Where the family reads both indices, step 1 is refused (`TwoBinders`).

**Decided** (Ev, PR 11430, 2026-12-26). A key stores each count with the
index that it counts; DESIGN `[repetition.keys]`. **Review tier: single,
full**, since a key that resolves to the wrong member says nothing.

## Closed

A key holds each count with the id of the index that it is a count of
(`KeyCount`, `crates/editor-core/src/operand.rs`), at every body seat, in
a list's left-out keys and rows, and in the read of a selection and of a
source. The door that writes a read fills the ids in from the family as
it then stands, and refuses where the family is gone. `Doc::key_fits` is
the one rule of which key names a member or a row, and a read whose key
does not fit is refused at evaluation as `MemberKeyUnfit`, in words of
its own.

`check_left_out` compares no ranks any more. It stays for the two input
rules that it asks again (a key longer than its family's, and two keys
that become one), which
`a-rank-change-leaves-readers-unsaveable` retires.

Pinned in
`crates/editor-core/tests/a_key_says_what_its_counts_are_of.rs`: the two
recipes, and random edits that write no key.
