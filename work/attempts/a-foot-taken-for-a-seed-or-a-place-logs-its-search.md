---
id: a-foot-taken-for-a-seed-or-a-place-logs-its-search
kind: issue
title: A foot taken for a seed or a place logs its search, so two lanes can part on how it was found
status: closed
opened: 2026-12-23
closed: 2026-12-24
pr: 10502
priority: P1
cost: M
refs: [a-point-past-a-spans-end-leaves-its-carriers-reading-on-the-record, a-one-sided-test-inside-a-search-logs-an-escalation-the-search-answers-past]
branch: attempts/foot-seeds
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
(`Curve3::on_carrier`, `Span::read`, `Span::place`, and the rays of
`solid_contain::curved_edges`, whose attempts leave no step) the search
leaves with its attempt. The readers below take the foot itself and still
log its search. **Any of them can part the lanes now** where one lane
admits a foot and the other holds an end or finds none, with the same
answer above it: the search is the one that parted in `cut_cylinder`. By
reading, none shown to part a document at its own site.

**The foot is a means** (a seed, a start, a bound; the answer is another
reading's, and which foot was found is a heuristic's choice, which
records nothing, DESIGN `[verdicts.consumers]`):

- `curve_pair::pose`'s `foot`: a seed the pose reads on;
- `curve_pair::walk`'s `polished_feet`: places `Span::contact` then reads;
- `curve_pair::pose::window`'s on reading: an anchor, any point of the
  carrier serves;
- `Span::beside`: a start for the closest pair's polish;
- `curve_face::store`'s `stored_beside`: a place whose tangent is read;
- `boolean/edge_join`'s `walk`, for the next station's seed.

**The foot is the question's answer, or what it is decided on**:

- `boolean/edge_join`'s `walk`, for the stations `one_carrier` reads
  (`Foot::on_carrier`, of a foot found outside the question) and for the
  joined edge's far parameter;
- `pair_section`'s `witness` (which component a point lies on),
  `polished` (a site's place, `settle_foot`);
- `certify`'s re-anchored ends (`SplineFoot`, `settle_foot`);
- `curve_pair::walk`'s `return_in`: the meeting's parameter;
- `offset_derive`'s `nearest`: the gap ranks the candidates.

## What a unit owes

The first kind off the record; the second asked once, the search inside
its question. Or an argument at the site why both lanes admit alike.

- 2026-12-23 — **`edge_join`'s far parameter, read back as decided**
  (by reading, not run): one decision reads it, `joined_spec`'s
  `edge_join_far_short_of_a_turn`, which says that the far end lies short
  of a whole turn, and it reads the parameter without the foot's reach.
  Over a box a member's own far parameter can lie elsewhere within that
  reach, which is at most a zero there, since `one_carrier` has read
  every foot on. Everything else about it is certified again: the
  parameter becomes the joined edge's `param_end` or `param_start`, and
  the kill that takes it certifies the edge on both ends. What is owed is
  the reach in that one margin, and the parameter handed on as `On`'s and
  not as a seed. (BOXFINISH foot-reading lane)

- 2026-12-24 — **Dispatched (ATTEMPTS), letter M, single and full**: the
  sort of each reader into "means" or "answer" is what needs checking.

- 2026-12-24 — **Built** (PR 10502). The foot has two doors, and which one a
  caller asks through says what it wants. `Curve3::foot`, `foot_within` and
  `seek_foot` give a place and record nothing (ledger row F55), and what
  `seek_foot` gives is a type of its own, whose parameter is had only inside
  a reading.
  `Curve3::settle_foot` gives the foot as the answer, one question
  (`FootRead::Found`). What reading each reader showed of the sort above:
  - **Moved to the means: `pair_section`'s `polished`.** It keeps the witness
    where no foot is found, and `foot_along` decides what it reads at either,
    so neither the search nor the choice is a reading (F65).
  - **No reader any more: `stored_beside`.** It takes the member's parameter
    and searches for nothing.
  - **`offset_derive`'s `nearest` rests on no far foot.** A gap at a seed no
    search admitted is only an upper bound on the distance, so a ranking of
    gaps can pick the wrong branch. A leaf and a witness that pick
    differently do show on the record, which holds each pair's sign; what
    does not show is another member of the box, whose own nearest branch is
    neither's pick. It ranks by what is shown at every member: the nearer
    branch is known to come within a distance that the other's whole run
    stays past (`Curve3::clear_by_or`). A first build refused where no foot
    of the far branch was found, which the review showed refuses ordinary
    bodies: an oval's far twin, asked from their common axis of symmetry, is
    searched to its farthest point.
  - **Safe by the foot's own type: `one_carrier` and `witness`.** A `Foot`
    holds whether it was admitted, and `Foot::on_carrier` answers On at an
    admitted one alone.
  - **`return_in` is one question**, `PairWalkRead::Return`.
  - **The joined edge's far parameter** is `On`'s in both places that read
    it, and in the second it was not read on the carrier at all.
