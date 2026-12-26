---
id: a-pattern-of-copies-each-cut-is-refused
kind: issue
title: A pattern of a family whose copies were each cut, split or mirrored is refused: only a pattern's own copies are placed as several
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-25
pr: 11186
---

Found by the review of PR 10938. A row of bosses is made, each boss is cut (`SessionOp::EachMember`), and the row of cut bosses cannot be patterned. The same holds where each was split or mirrored.

**Cause.** `placeable` (`crates/viewer/src/session.rs`) admits a family only where its node is a placement's copy (`moves_copies`), since that was the one family a placer read whole. A pattern of a pattern now reads each member by its keys (`combine::KeyBinder`), and nothing in that asks for a copy.

**Today** the refusal says that it is several bodies, and to unite them into one body first, which works.

**Closes when** a pattern of each such family lands, with a row for a cut, a half of a split and a mirror, and the tool measures its spacing.

*Built (the implementer):* a pattern, the spacing its tool measures and the product's door ask `repeatable` (`crates/viewer/src/session.rs`), which takes one body or any family, since each reads a family member by member. `Place` and the placement tool write one `Place`, which copies one body, so they refuse every family read whole.

**The step is measured past a member that a cut left nothing of.** One such member refused the whole measure, as "several bodies", though the measure meant to pass over it.

**A source of one member (`m = xs[1]`) is placed as that member.** The press read the pattern in its place: the copy took the whole pattern's place in the product, and the other members left it unsaid.
