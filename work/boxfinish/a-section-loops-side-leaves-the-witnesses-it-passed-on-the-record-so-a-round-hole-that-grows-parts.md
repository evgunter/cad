---
id: a-section-loops-side-leaves-the-witnesses-it-passed-on-the-record-so-a-round-hole-that-grows-parts
kind: issue
title: A section loop's side leaves each witness it passed on the record, so a plate with a round hole that grows is refused as parted once it is cut
status: closed
opened: 2026-12-25
priority: P1
cost: M
branch: boxfinish/a-square-hole-that-slides-certifies-once-cut
pr: 11155
closed: 2026-12-25
---


**The document.** A 3 × 3 plate with a round hole of radius `0.4 + s` (its centre fixed, or moving by `s` too), extruded
1 m, its lower half cut off by a slab. `s = 0 ± h`. Driven, every leaf is refused at once, `Parted` at the subtract, with
nothing turned, at `h` = 1e-3 (and, the centre fixed, at 1e-4 and 1e-5). A hole that only slides certifies in one leaf. What follows
was read with the centre fixed; the moving one parts at the same step.

**What parts.** `SolidPointRead::Read` Zero, a choice: the nominal's record holds six more than the box's (7,883 against
7,877 verdicts), two at each of three places, and nothing else differs.

**Who asks.** `boolean::join::resolve_roles_geometric` asks on which side of the other solid a section loop's faces lie, by
`shell_witness::complex_side` and `stands::ladder`: each vertex, each edge's midpoint and a point of each flat face, until
one reads In or Out. A witness on the other's boundary is passed and leaves `SolidPointRead::Read` Zero. One left undecided
is passed too, and leaves nothing. The side comes from the same later witness either way.

**Why the box leaves two undecided.** They are the section circle's two vertices, on the seam lines of the hole's two half
walls. `RuledRegionRead::OnBoundary` reads such a vertex's distance from the seam. It is zero at every member. Over the box it
encloses `[0, 12.5·h²]`: 1.26e-5 at `h` = 1e-3, 1.25e-7 at 1e-4, 1.25e-9 at 1e-5. With a fixed radius it reads zero. The
midpoints of the same arcs read on the wall over the box as well. Which term keeps the form from reducing is not traced.

**No member is built otherwise**: at `s` = ±1e-3, ±5e-4, ±1e-5 and 0 the cut body has the same faces, records, counts,
vertex order and names.

**The cure.** The side is one question: record the side, and none of the witnesses it passed. The class is
`work/attempts/a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node.md`, which measured this
same reader on another draw (2026-12-24). It is not on that row's second branch at `6ff1ce2750`. Reading the seam's
distance as the zero it is would certify this document and leave the class.

**Done when** both documents certify at `h` = 1e-3 in one leaf, and a row draws boxes for the reader and reads every member.

## Closed

PR 11155. `shell_witness::complex_side` is one question, and the document certifies in one leaf at `h` = 1e-3 (`crates/editor-core/tests/a_hole_that_moves_or_grows_certifies_once_the_plate_is_cut.rs`).
