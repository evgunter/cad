---
id: a-split-reads-a-walls-section-over-one-face-for-an-apex-germ-and-a-sections-angle
kind: issue
title: Two readers of a plane split read a wall's section over one face's reach, and not the wall's one choice
status: open
opened: 2026-12-27
priority: P2
---

Size S. Found by the review of PR 11757, by reading.

A plane split chooses once what it cuts a wall in, over every face on the wall
that it crosses (`chord_join::CutWall`, `[one-way.region]`). Two readers, both
run before that choice is made, still call `chord_join::wall_section` over one
face's own reach:

- `apex_germ` (`crates/topo/src/splitting/insert.rs`), which takes the ruling
  that a germ leaves a cone's apex along;
- `section_sine` (`crates/topo/src/vertex_section.rs`, reached from
  `splitting/classify.rs`), which asks whether a section leaves a vertex
  along a ruling.

Near the band, such a reading can part from the wall's: a tangent line where
the wall holds a pair, or rulings where it holds a conic. No pose was found
that it harms. The review's poses beside a cone's apex show none.

**What to build.** The wall's choice made before the reduction's readers, and
handed to them.

**Done** when nothing in a plane split calls `wall_section`.
