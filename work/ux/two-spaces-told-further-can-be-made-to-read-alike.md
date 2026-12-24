---
id: two-spaces-told-further-can-be-made-to-read-alike
kind: issue
title: Labels that themselves say "the space of ..." can make two spaces read alike
status: open
opened: 2026-12-24
priority: P3
cost: M
---

A space whose own name another reads as is told further, by what stands in
it (`crates/viewer/src/spaces.rs`, `name_of`). The kept index goes round
until no name that it has *not* told further reads as another
(`crates/editor-core/src/space_index.rs`, `SpaceIndex::of`). Two that are
both told further already are not compared again. So labels typed to look
like a told name, "the space of ..." in four places at once, can make two
of them read alike. Found by the lane on PR 10594, by reading.

**Why P3, though `crates/viewer/README.md` marks it *Not yet***
(`work/README.md`, Priority): nobody meets it by accident. It takes four
labels typed to imitate names that the viewer makes up.

**What would close it.** A last mark for names that still read alike once
all are told further, as the number is for those told by their body.
