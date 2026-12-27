---
id: an-agreeing-ladder-passes-a-face-whose-search-for-a-point-was-left-open
kind: issue
title: An agreeing ladder passes a face whose search for a point ran out on no margin, and the record does not say so
status: closed
opened: 2026-12-26
priority: P1
cost: E
closed: 2026-12-27
---

**By reading (main f53f2eb43b). No document is known.**
`stands::face_interior_point` says whether a point tried was left undecided
(`Offered::open`), since a ray walk that settles nothing, or a spline edge whose
pieces ran out, leaves no escalation (`certified_in_face`). `climb_cells` reads
`open` under `Route::Dropped` alone. Three readers drop it:

- `witness_rung` passes a face that offers no point, open or not, so
  `ladder_agreeing` answers on the other witnesses and nothing says that this one
  may have disagreed. Check 10 reads it (`witness_insides_everywhere`), and its
  premise, that no shell crosses another, is the thing checked;
- `ladder` under `Route::Kept` (`witness_insides`). A shell with no side is then
  refused (`PieceSortError::WitnessTouching`), so this one builds nothing;
- `planar_interior_point`, for `side_reader::aim_at`, where it picks a ray.

A leaf whose search ran out where the witness's did not is not split either, as no
mark is left.

Beside `work/attempts/two-ladders-in-a-row-certify-past-a-rung-that-the-box-and-its-witness-both-leave-open.md`,
which is about rungs that are named.

**Done when** the agreeing ladder leaves such a face open, with a row.

## Closed (2026-12-27)

By reader:

- **The agreeing ladder**: a face's search is a rung of its own, ahead of its point's
  (`stands::agree_cells`), and says what it left (`stands::Left`). Over a box, one that refused a
  point on no margin is not answered past, whether its face goes on to offer a point or not, and the
  record names it (`agreeing_rungs`, left unread) or holds what stands beside it. One whose every
  refusal is in band at every member is answered past, as any such rung. At a point a witness that
  decides answers past both. *Not yet* where the box's own witness leaves the same search open: the
  leaf then certifies with nothing read
  (`work/attempts/two-ladders-in-a-row-certify-past-a-rung-that-the-box-and-its-witness-both-leave-open.md`).
- **The aim** (`side_reader::aim_at`): a face whose search ran out and found no point ends its ray
  unsettled, and no longer as one that no member aims at. One that found a point owes nothing, since
  every aim reads the side.
- **`Route::Kept`** is as it was: a shell with no side refuses, and a drive bisects a node that
  fails.

**Not every such search is settled by a smaller box.** A spline that runs to and fro over one segment
two hundred times runs out at a point and over a box of any width about it
(`a_point_a_spline_edge_ran_out_on_is_undecided_with_no_escalation`), so a drive that asks there
splits to its budget. None of the corpus's documents and none that `sym_9_retry_interval` names
gets as far as a face in this ladder, or searches a face for an aim.
