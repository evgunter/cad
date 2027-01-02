---
id: a-split-refuses-a-name-keyed-by-its-read-of-the-cut
kind: issue
title: split refuses a kept operation's name that says through which read it took a body of the cut in, which it can now write again
status: open
opened: 2027-01-02
priority: P2
cost: E
---

A kept `⊔` or union lists a cut copy `x`. One of its faces is painted, measured
or selected, and its name says it came in through the read of `x`. A split that
cuts `x` refuses with `SplitError::NameStraddlesCut` (`crosses`, `kept_key`, in
`crates/editor-core/src/refactor.rs`). The refusal was added because the read is
written afresh and nothing said as what.

`MovedReads` now says what each node reads where it read `x`, and a name keyed by
a pick whose path goes through `x` is written by it already (`Crossing::read`).

The refusal is also wider than its reason. It looks at every read in the name, so
it refuses a name of a kept union over a pick where the read of a cut copy is
inside the cut's own list, which the part's spelling maps
(run 2027-01-02: a union of `pick(c, [x])`, `x` a copy of a list in the cut).

**Wanted:** the name is written with the read as its node has it now, and the
refusal goes, or stays for what that cannot write. One test of
`asm4_split_inline.rs` pins the refusal.
[a-union-renames-what-its-members-hold-when-one-is-re-pointed](a-union-renames-what-its-members-hold-when-one-is-re-pointed.md)
counts how often it is met.
