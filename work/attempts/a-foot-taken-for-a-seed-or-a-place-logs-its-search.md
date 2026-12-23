---
id: a-foot-taken-for-a-seed-or-a-place-logs-its-search
kind: issue
title: A foot taken for a seed or a place logs its search, so two lanes can part on how it was found
status: open
opened: 2026-12-23
priority: P2
cost: M
refs: [a-point-past-a-spans-end-leaves-its-carriers-reading-on-the-record, a-one-sided-test-inside-a-search-logs-an-escalation-the-search-answers-past]
---


## The finding

`geom::one_foot`'s search admits a foot by logged decisions
(`curve_foot_on`, `curve_foot_bracket`, `curve_foot_held_end`,
`curve_foot_band_end`). A point scalar can admit a foot where a box
proves no enclosure of one, so one lane logs an admission the other has
no counterpart for. `cut_cylinder`'s `Assemble` node held 304
`curve_foot_on` at `f64` and 136 at `Interval`, at a box of no width
(measured by the lane deleting the sweep-leaf switch, 2026-12-23), under
`splitting::containment`'s `hit`.

Where the foot is a step of a question the reader door records
(`Curve3::on_carrier`, `Span::read`, `Span::place`) the search leaves
with its attempt. These readers take the foot itself and still log its
search (read, none shown to part):

- `edge_join`'s `Piece::walk`;
- `pair_section`'s site readings (`foot_within` over the tube's pieces,
  and two `settle_foot` calls);
- `curve_pair`'s `walk` (a return's foot, a run's seed), `pose` (a
  seed) and `pose::window`;
- `offset_derive`'s gap and `certify`'s re-anchored ends.

`Foot::seed` certifies nothing, so a reader that takes only a seed makes
a heuristic's choice, which records nothing (DESIGN
`[verdicts.consumers]`). A reader that takes a place rests on the
admission, and its question is whether there is a foot.

## What a unit owes

Each reader sorted as one or the other, the first kind off the record and
the second asked once; or an argument at the site why both lanes admit
alike.
