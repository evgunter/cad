---
id: a-pattern-of-copies-each-cut-is-refused
kind: issue
title: A pattern of a family whose copies were each cut, split or mirrored is refused: only a pattern's own copies are placed as several
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Found by the review of PR 10938. A row of bosses is made, each boss is cut (`SessionOp::EachMember`), and the row of cut bosses cannot be patterned. The same holds where each was split or mirrored.

**Cause.** `placeable` (`crates/viewer/src/session.rs`) admits a family only where its node is a placement's copy (`moves_copies`), since that was the one family a placer read whole. A pattern of a pattern now reads each member by its keys (`combine::KeyBinder`), and nothing in that asks for a copy.

**Today** the refusal says that it is several bodies, and to unite them into one body first, which works.

**Closes when** a pattern of each such family lands, with a row for a cut, a half of a split and a mirror, and the tool measures its spacing.
