---
id: two-leaning-faces-on-tall-blocks-are-two-carriers-to-the-assembly
kind: issue
title: Two blocks whose touching sides lie within ε as far as they run are recorded as touching when half a metre tall and not when twenty
status: closed
branch: honeone/leaning-faces
opened: 2026-12-25
closed: 2026-12-30
priority: P1
cost: M
refs: [two-readings-of-one-carrier-stand-side-by-side-at-the-glue-and-the-class, lever-a-declared-pair-by-its-contact-patch-not-both-whole-faces]
---

Found by the plan for PR 10991, on `main` and with that PR alike.

## What goes wrong

Two blocks side by side, touching sides 0.5 wide, the second's leaning 0.9 ε into
the first at its far end. Their distance does not change with their height. An
assembly of them records the touch, an edge pair and a face pair, when they are
0.5 tall, and **records nothing when they are 20 tall**. Flush blocks 20 tall
have both records. DESIGN `[topology.records]` says that a touch is always
recorded, and `[topology.census]` that the number is read between the two cells
and never between the planes that they lie on.

What follows is refused, where the same over flush blocks builds. The tool is a
prism with an edge 30 long over the seam's middle, at a bearing of 255° or 285°;
the blocks are whole or split across; ε 1e-9.

| Height | − and ∪ at 255° | −, ∩ and ∪ at 285° |
|---|---|---|
| 0.5 | build | − builds, ∩ refuses |
| 2, 4 | `ResultInvalid`, `CoincidentWedgesOverlap` | `Coincidence(Sectors, Moot)` in band |
| 6, 8, 20 | `CoincidentWedges { fault: Overlap … }` | the same |

Since PR 11081 the split itself refuses at 20 tall and a lean of 0.9 ε:
`Split(Finish(ResultNotAtRest { side: Below, findings: NotFinished { findings:
[CoincidentWedgesOverlap { edges: [8v1, 18v1], witness: "(1.5, 1.0, 10.0)" }] } }))`.

It is the same in both orders of the assembly. (∪ at 285° refuses over flush
blocks too, and ∩ at 255° builds at every height.) The pose is `a_long_edge_over_a_seam_within_the_band_is_named_as_over_a_flush_one`'s
in `crates/editor-core/tests/emit_crossing_sense_at_a_tie.rs`, with its height,
verb and bearing changed.

Since `main` at `91dc5c2adf` some of these refuse sooner: with blocks 60 tall and
a lean of 0.3 ε, splitting the assembly across refuses already
(`ResultNotAtRest`, `CoincidentWedgesOverlap`).

**Main red (slow set) since PR 11081** (d0ce4af3fa6, 2026-12-29): that test
fails at ε 1e-9, and passes at 3ac759d1da6, the merge before it. Its ∩ at 255°
over blocks 20 tall, split across and leaning 0.9 ε, refuses at the split, the
same way (edges at (1.5, 1, 10)). The table above was taken before it.

## The cause, by reading and not proved

`boolean::carrier_pair` reads whether two faces are on one carrier over one ball
round both faces (`pair_extent`, `glue_extent`). At 20 tall that ball reaches 10,
over which a lean of 0.9 ε in 0.5 is 18 ε, so the faces are two planes to it.

## Moved from CENSUSREAD, 2026-12-29

The cause is in `crates/topo/src/carrier_pair.rs`, and not in the census. It is
the first call that `two-readings-of-one-carrier-stand-side-by-side-at-the-glue-and-the-class`
says has to be fixed, and the lever of HONE's
`lever-a-declared-pair-by-its-contact-patch-not-both-whole-faces`: one ball round
both whole faces. New here is a body that the census then names no touch of.
Nothing of it was begun.

## 2026-12-29: two units, the wedges' lever first

The door's reading over the faces' own region gives the assembly its face record
at heights 6, 8 and 20. Alone it makes the split refuse in five poses where it
builds today, and cures none of the table: the census then reads the leaning
walls' material wedges, at the edge's length and not at the faces' run, and calls
0.9 ε an overlap. So `line-wedges-lever-their-signs-by-the-edges-length` lands
first, on `honeone/wedge-lever`, and this unit is stacked on it.

## Closed

Three readings took the blocks' height for the faces' run, and each now takes
the faces' own.

- **Whether the sides are one carrier** is asked over the two faces, and what
  they do not settle as one is answered over the ball round both, as before
  (`geom_brep::carrier_eq::pair_door_reading_over`). The assembly records the
  touch at every height from 0.5 to 20.
- **Whether their walls overlap along the seam**:
  `line-wedges-lever-their-signs-by-the-edges-length`.
- **How the germs lie round the point where the seam pierces the tool's foot**
  (`topo::boolean::vtxfac::read_vertex_on_face`). The two sides' germs run 0.4 to
  0.5 in their faces, and were ordered at half the height of the seam's edge:
  1.8 ε at 2 tall, in band, and from 20 tall a definite order that could be the
  wrong one (`ClassificationInvariant`, "a pierce's runs read as crossing chords"). A
  germ in a flat face is now weighed no longer than its face runs along it
  (`topo::wedge_reach::run_above`).

Every − and ∩ of the table builds, whole and split, with the flush blocks' faces
and volume, at 0.5 to 20 tall and both leans. ∪ at 255° builds too. ∪ at 285°
refuses, as over flush blocks: they say `TouchesItself`, and the leaning ones at
2 to 8 tall `SeamWedge` in band. Pinned by
`crates/topo/tests/a_tool_over_the_seam_of_two_leaning_blocks_cuts_them_as_flush_ones.rs`.

In a document, one of these cuts still refuses, in its names and not in its body:
∩ at 285° over split blocks 0.5 tall (`Naming`, `NameRead::OnMemberEdge`, 1.44 ε).
