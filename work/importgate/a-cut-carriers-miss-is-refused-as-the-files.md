---
id: a-cut-carriers-miss-is-refused-as-the-files
kind: issue
title: import: where every ball cuts a marched section beside the edge and the printed edge then misses it, the refusal says the file's statements miss each other, and not that the carrier was cut there
status: open
opened: 2026-12-26
priority: P3
cost: E
---

Import marches an edge's section over wider and wider balls until a whole span
of the fit lies between the edge and the branch's cut
(`geom_brep::section_domain::clears_its_cuts`). Where no ball gives that, the
widest that answered is taken (`Standing::Cut`, `served_pair` in
`crates/step-import/src/build.rs`).

Nothing is taken on trust there. The march certifies the carrier within the
run's band of both surfaces over its length, the printed edge is held to it at
the file's band (`on_description`), and the built edge is certified on both
surfaces at the run's band. But where `on_description` then refuses, it says
only how far the file's statements miss each other. A carrier cut beside the
edge is loosest there, so some of that distance can be the fit's and not the
file's.

No file is known that takes this path and refuses.

## Done when

The refusal says that the section was cut beside the edge's end, or no pair of
surfaces reaches that arm.
