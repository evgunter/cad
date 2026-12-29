---
id: revalue-reads-most-of-the-embedding-question-only-to-its-first-tie
kind: issue
title: revalue_corpus is red on plate_param, whose two builds halve a cell across either of two equal widths and part there
status: open
opened: 2026-12-23
priority: P2
---

## Since merge 6

The file is main's. It has no `compare_question` and no `ASKED` table: every
decision is a choice, a check or a step, and the question's are checks. The four
rows planted on an ask went with them (`an_ask_ends_at_a_tie_…`,
`an_ask_that_shows_nothing_…`, `an_ask_past_the_builds_parting_…`,
`a_pick_answered_apart_…`). What follows was measured on the gate's file before
that. The tie in `clearance::split_axis` is as it was.

## Finding

`crates/editor-core/tests/revalue_corpus.rs` re-valued the embedding
question's margins ask by ask, each to the first decision the two builds
answered apart (`compare_question`, `ASKED`'s table). boss_union's asks are read
whole with the copy picks left out (audit row F31's, `COPY_PICKS`).
plate_param's and cut_cylinder's are read as taken, and end at their first
tie. A constant that should have moved, first read past it, goes unseen.

## Why the other two do not leave the picks out

- **plate_param.** Its second deciding ask then parts at 5,013 of 5,257 with
  no answer turned, at 1e-9. `clearance::split_axis` halves a cell across the
  wider of two widths (`rv > ru`) that are one in ℝ, so the last bit picks,
  and no decision records it. At 1e-6 the walks go apart later and decide the
  same predicates over other cells for a while, which reads as a laundered
  `bool_contact_edge_length` that is none. With the pick steadied (the first
  axis kept unless the other is wider by more than 2^-40 of it) the ask is
  read whole at 1e-9: 1,048 margins moved and re-valued. `split_by`'s pick,
  which cell to halve, is tied there too; steadying it alone changes nothing,
  nor does adding it.
- **cut_cylinder.** At 1e-6 and 1e-12 an ask then ends at 660 of 926 on a
  `curve_foot_held_end` of 0.5 against -0.5: the foot was sought from another
  end after a rounding tie, which is no tie by the row's rule, and its margin
  is opaque. At 1e-9 both asks end at rounding ties of `curve_foot_nearer`
  (audit row F32), and more would be read than now: 743 margins moved and
  re-valued against 590.

## What steadying `split_axis` moves in topo

Read at `004b931db8e`, default ε, over 1,244 clearance, embedding and shell
tests of topo's lib, three of them stopped before they ended, and none of
sweep's. Two moved:

- red to green:
  `narrow_faces_rows::a_face_narrower_than_the_band_is_refused_by_tier_3_or_a_distance`,
  a known red of the gate;
- green to red:
  `revolved_notch_bodies::at_interval::rows::a_notch_whose_rim_stands_inside_the_band_over_its_plate_is_refused_in_every_pose`.
  The notch 0.3 bands over its plate, at non-dyadic coordinates, is still
  refused, but as `BandGap` where the row pins an in-band stop.

## On main's PR 10051, `plate_param` is red and is the only one asked

Main's PR 10051 reads a part beside a face it is clear of by its feet, at
`Interval`. Decisions the recorder sees inside the asks, `p0` build, in step
at 1e-9, on the gate `758e427dbb` merged with main just before that PR and
just after it:

| document | before | after |
|---|---|---|
| `boss_union` | 15,322 as taken, 11,439 less the copy picks | 0 |
| `cut_cylinder` | 8,468 | 0 |
| `plate_param` | 12,751 | 310 |

`boss_union` and `cut_cylinder` are now held at no decision there.

**`plate_param` parts at its eighth decision, with no answer turned**, so
`revalue_plate_param` and `revalue_plate_param_apart_to_its_parting` are red.
Three measurements, on `81b220626a`:

1. The decision is `bool_contact_vertex`, the distance of a station from a
   vertex of its face. `p0` stands at a cell's centre on the plate's top,
   (2.75, 1.25, 0.5), and reads 0.838; `p1` stands on a face of six vertices,
   done with them, and reads an edge's length, 0.25.
2. Its margin re-values to nothing: a station's coordinates enter by
   `Real::from_computed` (`topo::contain::station_step`), so they are opaque.
   No constant stands where a function of the variables should, and neither
   margin is near rounding.
3. What parts them is `split_axis`: over the plate's top the two widths are
   1.0 and 1.0 at `p0`, and the last bit picks at `p1`. With the pick steadied
   (the first axis kept unless the other is wider by more than 2^-40 of it)
   the ask is read whole, 310 of 310: 196 opaque, 72 moved and re-valued, no
   parting, and the test passes on its floor of 57 as it stands.

The steadied pick chooses another cell to cut on every body with such a tie,
so it can move split counts and what finishes within the budget. It is a PR
of its own, run over topo's and sweep's slow rows with verdicts compared and
split counts before and after.

**What the recorder does not see cannot be replayed.** The coincidence door
discharges a margin by its entry on the session's list
(`editor_core::coincide::replay`, `discharge_or_why`). A decision is put
there only by `Sym`'s own sign (`geom_core::sym::deferred::defer`), and
`Interval::sign_within` answers a plain enclosure with no entry, which reads
as unproven. The feet's reader names no body scalar; only its stations come
back to one, opaque.
