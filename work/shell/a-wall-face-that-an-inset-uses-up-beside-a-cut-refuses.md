---
id: a-wall-face-that-an-inset-uses-up-beside-a-cut-refuses
kind: issue
title: a round wall refuses to shell where an inset parts one of its faces in two beside a straight cut, joins two into one, or uses one up
status: closed
opened: 2026-12-26
priority: P1
cost: H
branch: shell/inset-with-other-faces
closed: 2026-12-29
pr: 12183
---

**Closed by PR 12183.** A moved wall may have other faces than the wall had. The
map of a move says what each is (`topo::FaceOrigin`): one old face, several in
one, or a part. A face that no face of the result is of is used up.
`ShellNaming::inner` carries that, and the names are made of it
(`crates/editor-core/src/names/README.md`, N2). The bodies below are rows of
`sweep`'s `shell_pipe_tee` (`a_wall_whose_inset_has_other_faces_shells`,
`a_wall_whose_inset_uses_faces_up_shells`, and each with its ends open), of
`editor-core`'s `a_shell_names_the_parts_of_a_recut_seam` and, read back from
STEP, of `step-import`'s `a_read_back_body_whose_seam_slides_shells`.

What follows is the finding as it was filed.

Where a move refuses on a round wall's straight cut, the offset door takes that
line of cuts off, moves the rest and lays it again
(`crates/topo/src/cuts.rs`). It asks that the moved wall has the faces the wall
had, each once. Where the move parts one in two, makes two one, or uses one up,
`TakenOff::lay` says `Unlaid::PartLost`, and the door returns what the move
first refused on, as it did before cuts came off (`MovedCornersPass`,
`CornerSection` or `MovedEdgesMeet`).

The inset solid is an ordinary one in each of these. Runs have radius 10 mm and
the wall is 1 mm:

- an outline of four arcs, two corners at 40° to 50° either side of a through
  hole of 6 mm: the widened hole reaches both rulings, and the face between them
  is two, one at each end of the hole;
- an outline of six arcs, two corners at 30° either side of a branch of
  5.3 mm: both rulings leave the branch's loop, and the two faces between them,
  one at each end of the branch, are one;
- two holes that overlap along the run, a seam at their waist: a strip
  1.2 mm wide between them is used up.

A review drew rods at random so that the inset changes what a seam meets, and
shelled each closed, opened and read back from STEP. The more arcs the outline
has, the more of them refuse so:

| Arcs of the rod | shell | refuse so |
|---|---|---|
| 1, 2 | 43 | 0 |
| 3 | 51 | 2 |
| 4 | 41 | 10 |
| 5 | 45 | 40 |
| 6 | 42 | 48 |

The first two bodies above are held to a refusal in words by
`shell_pipe_tee::a_wall_whose_inset_has_other_faces_refuses_in_words`, which
turns when this is built.

A cavity whose wall has other faces needs `ShellNaming::inner` to say which
face has no twin, which has two, or which two share one: `crates/topo/src/moved_cells.rs`
says that for edges and vertices alone.
