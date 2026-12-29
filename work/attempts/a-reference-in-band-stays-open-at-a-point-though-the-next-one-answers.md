---
id: a-reference-in-band-stays-open-at-a-point-though-the-next-one-answers
kind: issue
title: A reference read in band at a point stays open on the record though the next one answers, so nothing that holds the pose can certify
status: closed
opened: 2026-12-26
closed: 2026-12-29
priority: P1
cost: M
---

**A document that certified stopped certifying at PR 10991** (merge `7fea6952022`), driven on
that merge and on its parent `ae439362674`, one leaf, ε 1e-9:

| half-width of the box | parent | merge |
|---|---|---|
| 1e-9 | certified | refused, `SliverTerminal` on `topo::LinkRead::Wedge` |
| 1e-6 | certified | the same |

The refusal is final: the box is not split, since no narrower one decides the reading.

**The document.** A rod of radius 1 about `y`, from `y = -1` to `4.2e-5`. Less all over `y = 0`
for the turn 0 to 0.9, less all over `y = -0.2` for 0 to 0.3 and for `2.3 − 2π` to 0. A bell stands
on it over the turn 0 to 0.7: the outline `(0, 0)`, `(1, 0)`, an arc of radius 0.5 (bulge `−tan(π/8)`)
to `(1.5, 0.5)`, `(1.5, h)`, `(0, h)`. The box is `h = 2`, the top of the bell, which is nowhere near
the reading. It is `editor-core`'s `a_half_ball_on_a_rod_certifies_interval.rs` with these outlines.

**The reading.** At a corner that the two solids share, `Cone::reads_with`
(`crates/topo/src/link.rs`) asks where a flank's direction lies (from `recl::resolve_edge_edge`). It
draws an arc to one reference after another until one reads. The first is refused in band,
`LinkRead::Wedge` at 2.36e-9, and the next one answers. The ladder climbs under `Answering::First`,
so the refused one stays live on the record. The body is right: by itself at `f64` the pose builds in
all six operations at the closed-form volumes
(`a_corner_in_band_far_off_leaves_the_walls_side_read` in
`crates/sweep/tests/a_body_on_a_rods_cap_glues_as_its_rim_reads.rs`). The reading is in band at the
witness itself, so nothing that holds this pose can certify at any width.

PR 10991 changed how far out a reference's side of another sheet is read. How that brings this
reading into the band was not traced.

**PR 10855 keeps it.** That sweep row, as it then stood, was run on that PR's head (`0ae95557436`) at `f64`, and the
same reading is open there; the document was not. Its row
`a_reference_in_band_is_left_beside_the_answer` holds that the record has "the answer and the one
escalation, so a box that read so would split". Its argument, at `Cone::reads_tied`:

> **What was left undecided ahead of the answer stands beside it**: a reference refused in band leaves
> its escalation, and no leaf certifies on the question. One lost on no margin leaves nothing. Over a
> box, the reference that answered after it is decided for every value the box stands for, so each of
> them has it to answer by, whichever it reads first, and none refuses but by its own rounding at the
> box's end.

The same doc says that every reference of a cone at one vertex reads one class. If so, the refused
reference could only have given the answer that the next one gave, which is what `Answering::Any`
is for (`crates/geom-core/src/ladder.rs`): its reading would be superseded. **The question** is
whether that premise is good enough for it here. A cone of several vertices does not have it.

**Done when** the document certifies in one leaf at 1e-6, or the reason that it must not is written
at the reader.

## Closed (2026-12-29): it certifies, and the premise is not needed

The document certifies in one leaf at 1e-9 and at 1e-6
(`a_bell_on_a_stepped_rod_certifies_in_one_leaf` and its wide twin, in
`editor-core`). It had two readings open, and this row knew the first:

- **The refused reference**. All that it left open is in band at every member of
  the box, so none can answer by it, and each goes on to the same later ones,
  whatever class it would have read. It leaves nothing beside the answer
  (`Answering::first_over`).
- **In the reference that answers**, a ray of a wedge that the point is out of by
  the wedge's other ray. The document needs this where an arc is shown to miss a
  sector (`Sector::misses`); `Sector::place` reads a wedge alike.

A reference that a member may still read stays open, and splits the leaf. To drop
that one too would need every reference to read one class, which fails where
corners share material: of 87,757 answered boxes of such cones, 117 clean ones
then hold a member of another class, against 52 today. The 52 are
`work/honeone/a-box-of-a-cone-whose-corners-share-material-is-read-past-a-lost-reference.md`,
and the same rule for other ladders is
`a-first-shaped-ladder-keeps-open-a-rung-that-no-member-could-answer-by`.
