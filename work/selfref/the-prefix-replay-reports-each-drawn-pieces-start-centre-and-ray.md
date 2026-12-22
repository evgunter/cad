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
the coverage corpus (`common::coverage_corpus()`, the census corpus
whose rows cover every declared verb; the cut's "differential corpus"
is read as this one) and of an arc-incoming seam fixture, keyed on
`Verb::ALL`, at `f64` and at `Interval` guided by the `f64` record, each
emitted piece keeps its place, start and carrier to the bit in every
longer prefix. The one move is the seam fillet's close (`to(Start)`),
which retrims the first piece, a straight (Q3), on one of two arms of
`Core::retrim_first`. After a line incoming (`fillet(r)`) the start
moves along the piece's director and its ray stays to the bit. After an
arc incoming (`arc_fillet`) the start is the tangency's projection off
the fillet's centre and the piece takes its stride again from its
chord, so its ray turns too: on the fixture
`at(0,0).angle(0).line(3).angle(2).arc_fillet(Sweep{3.5, Left, 1.9},
0.3).to(Start)` the start goes from (0, 0) to (−2.857…, 5.6e−17) and
the ray from (1, 0) to (1, −9.5e−18). The test holds the start's
distance off the old line, and the chord arm's turn of the ray, within
`RETRIM_SLACK` (1e−12), and requires each arm to be reached at both
lanes; the coverage corpus reaches only the line-incoming arm, which is
why the fixture is there. In the corpus the retrimmed first piece is
also a fillet's run in, not only a leg. The designers' second unverified fact is pinned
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

