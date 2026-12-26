---
id: a-split-passes-over-a-mate-whose-member-an-expression-picks
kind: issue
title: Split passes in silence over a mate that crosses the cut, where an expression picks the member that a side reads
status: open
opened: 2026-12-26
priority: P1
cost: M
refs: [a-rank-change-leaves-readers-unsaveable]
---

From the designers of the stale-reads fork (2026-12-26). The solve half
was run on main at `c10d6c7bd0`; the split half was read, and not run.
(REFS orchestrator)

`split` gathers the mates that cross the cut through
`mate::member::head_of` (`crates/editor-core/src/refactor.rs`). A side
whose index is an expression has no head there, so the loop goes on to
the next mate and records nothing. ASSEMBLY AQ8 allows a skip because
such a mate "never solved". This one did: with a pattern's two members 5
apart along z, a side at `3 mod 2` seats the top at z = 6, as `1` does,
and one at `4 mod 2` at z = 1.

A side like that is reached by redefining the written index it reads as
an expression. The document does not save then
(`a-rank-change-leaves-readers-unsaveable`).

**Closes when** `split` refuses, naming the mate, and a test shows the
seat that a computed index gives. Still to look at: with `k mod 2` the
placement is a family, and `SolvedPoses::placement` answers the identity
for it. Nobody has checked its members' poses.

**Decided** (Ev, PR 11430, 2026-12-26). A mate's side is a seat like any
other (REFERENCES DM3), so `SideIndex` goes, and `split` refuses naming
the mate. If a mate inside a pattern does not seat its members rightly,
it goes back to Ev. **Review tier: single, full**, since a part seated
wrongly says nothing.
