---
id: section-face-and-hole-rim-are-ordinals-over-their-group
kind: issue
title: HoleRim { hole } is an ordinal in the shell's pairing order, so a new hole can renumber the others
status: closed
closed: 2026-12-24
opened: 2026-10-06
priority: P3
design: true
cost: M
---

`RoleSeg::HoleRim { hole }` (`crates/editor-core/src/names/role.rs`) numbers a
shell's holes in the kernel's pairing order (`names/emit_shell.rs`). So adding a
hole can renumber the others and re-point what cites them. A kernel change to
the pairing order would do it with no edit at all, and silently: PR 4224's
review measured that happening to `SectionFace`'s index, for a change to the
split join's visiting order.

**The question.** What vertex- or face-local fact could name a hole rim in place
of its number? Measure first whether the renumbering happens through today's
edits.

`SectionFace`, the other ordinal this row was filed over, carries no index since
PR 5426: several pieces in a half are told apart by the operand faces across
their edges (`names/README.md`, N2). It is the precedent for an answer here.

Found by the designer pair on PR 4134 (fork-log row 73).

## Closed

`HoleRim` is retired. A hole's rim is `RimEnd`, named by the edges of the hole
that it stands on, so a new hole renames no other
(`a-wall-does-not-end-square-at-an-opening`).
