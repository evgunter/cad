---
id: a-sites-place-on-its-section-is-kept-in-three-places
kind: issue
title: Where a site stands on its section is kept in three places, under three keys
status: open
opened: 2026-12-28
priority: P2
cost: M
---

From the review of PR 11972 (style, sure). In `crates/topo/src/boolean/`:

- `section_table::GermSite` keeps a site's reading by the pair of surfaces, for as
  long as one mint, since several germs share it;
- `HalfGerm::foot` is the germ's own place, from its mint to the join;
- `SectionTable::germ_foot` keeps, by operand, half-edge and pair, that place again
  with the way the germ leaves along its carrier, and reads both for a germ whose
  mint read no foot.

**What to build.** One home for the place: the germ holds its foot and its heading
from its mint, and the join's cache goes, or keeps only what a mint cannot read.

**Done** when a germ's place is stored once.
