---
id: the-prefix-replay-reports-each-drawn-pieces-start-centre-and-ray
kind: unit
title: The prefix replay says, for each piece it has drawn, where it starts, its arc's centre and its straight ray
status: closed
opened: 2026-11-02
priority: P1
cost: M
parent: a-profile-cannot-refer-to-its-own-earlier-parts
closed: 2026-12-22
branch: selfref/prefix-replay-reports-pieces
pr: 9756
---


Unit U2 of `work/selfref/a-profile-cannot-refer-to-its-own-earlier-parts`, the build Ev ruled on `[ev]` PR 6289. The scope, the crossings and the pinned mechanic are in that row's 2026-11-02 cut section, under U2. Its design residue (Q1–Q15) was ruled on `[ev]` PR 6346; see that row's ruled section. Cut by the VSEAM orchestrator.

## Closed

`profile::prefix_emission(steps, structure, tol)`, a public door beside
`pen` through the one `walk`, answers a `PrefixEmission`: per piece a
step of the prefix emitted, named `(step, PieceRole)`, its start and its
carrier (`PieceCarrier::Arc { centre }` or `Straight { ray }`, the
director its segment stores). `PrefixEmission::of(piece)` answers
`Emission::NotYetEmitted` for a piece no step of the prefix emitted: a
step past the prefix, or a fillet's run in and arc until the step that
binds its arrival. A drawn piece is read off the chain's stored segment
as it stands at the prefix's end; a piece its fit draws as no segment
(Q13) is reported from its construction, recorded where the lowering
marks it undrawn (`Core::not_drawn` now takes it). A closing chain
reports through a sink on its guide (`Emitting`, as `Drawing` is), since
its close consumes the core; a complete-loop form is read off its loop.

The first pinned mechanic, `tests/prefix_emission.rs`
(`no_later_step_moves_an_emitted_pieces_start`): over every prefix of
the coverage corpus, keyed on `Verb::ALL`, at `f64` and at `Interval`
guided by the `f64` record, each emitted piece keeps its place, start
and carrier to the bit in every longer prefix. The one move is the seam
fillet's close (`to(Start)`), which retrims the first piece's start
along its own line (Q3); the test holds it to that and requires the
corpus to reach it. In the corpus that first piece is also a fillet's
run in, not only a leg. The designers' second unverified fact is pinned
beside it: the first piece starts at the entry's bound point
(`prefix::loop_start`) until that retrim. Siblings: a fillet's pieces
are `NotYetEmitted` before its arrival; a `Zero` run in and an exact-fit
far end are reported from their construction; a circle emits both
semicircles at its step.

Sweep (writes that could move an emitted start, in `path.rs`,
`family.rs`, `onto.rs`, `open.rs`, `shape.rs`, on `.at =`, `verts[..]`
writes, `verts.*_mut/insert/remove/…` and `.leaving =`):
- `Core::set_leaving`'s `verts.last_mut()`: sets the segment leaving the
  head, the piece being emitted; moves nothing earlier.
- `Core::retrim_first`'s `first.at = to` and `verts[0].leaving`: the seam
  fillet's retrim, the pinned exception.
- `the_door_refuses_a_stored_line_whose_stride_misses_its_end` forges
  `verts[0].leaving`: a unit test only.
- `shape.rs`'s `walk.at = i`: the walk's step index, not a vertex.

Blind spot: a vertex replaced wholesale rather than written field by
field. Second pass on `Vertex::at(` and `Vertex {`: only `Core::seed` and
`Core::push` mint one, both appending. Canonical reordering happens in
`validate`, after the replay, and the report names pieces, not
positions.

