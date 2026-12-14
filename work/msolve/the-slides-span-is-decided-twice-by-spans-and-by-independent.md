---
id: the-slides-span-is-decided-twice-by-spans-and-by-independent
kind: issue
title: A carried-axes set's span is decided by Chart::spans in the settle and by independent in the read-back: two spellings of one decision
status: open
opened: 2026-12-09
priority: P1
cost: M
---


Found by the review of PR 8876 (`msolve/the-read-back-solves-on-the-directions`).

A set of slides along carried target axes beside a plane mate is
admitted by two decisions that state one fact, that the slides' parts
in what the mate leaves span it:

- `mate::value::settle` admits a carried-axes set through
  `Chart::spans` (`crates/editor-core/src/mate/value.rs`, `fn spans`,
  near line 738). It decides the component of `n` along the unwritten
  axis, `mate_chart_slides_span`, levered over the session box, and
  skips `independent` for such a set ("Carried axes alone were admitted
  by their span above").
- `mate::value::read_back` decides the same set through `span` /
  `independent` (value.rs `fn span`, near line 896): the determinant of
  the slides' directions across `d`, `MATE_SLIDES_INDEPENDENT`, levered
  the same way.

The settle's comment says they agree "exactly where they span it". But
they are separate quantities decided at separate band edges, so at the
edge they can disagree. The gap runs one way: the read-back can answer
values for a set whose settle refuses `SlidesDoNotSpan`. A gesture can
then write values that the placement it writes them for will refuse.

**Owed:** one decision of a carried-axes set's span, read by both the
settle and the read-back. Either the settle decides `span` for every
set, or the read-back reads `Chart::spans` for a carried-axes set
through one shared door. The row should pin a copy direction at the
band edge where the two read differently today.
