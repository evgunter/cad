A gap of two edges leaves a box's record equal to its members', and closes boxes that it could not close before. The document of PR 11849 is now driven to an end: 26 leaves certify, and what is refused is where its assertion meets its bound.

## What happens on main

`Link::lowest_on` reads a link's least along a segment at the segment's ends, at each piece's nearest point, and where two pieces tie. Over a box some of these have no place, and `past_lost_roots` bounds what they can hide. Two things kept such a box from certifying:

1. **The places read are on the record.** A member has a place that its box has lost, and reads it. So the two records differ with nothing open, and the leaf is refused outright (`Parted`).
2. **A distance is measured at the place that is none.** `meets` asks whether the segment meets a piece at the piece's nearest point. Where that has no place the margin is invalid whatever the box, and the leaf never closes. It is so at a point as well, for a segment exactly level with a piece.

## What it is now

- **The least is a step** (`k_stats::step`): where it reads and nothing in it is left undecided, it leaves nothing on the record. The least encloses every member's, whichever places it is read at. A refusal, or any reading in band, keeps the whole record, as before.
- **`meets` answers `None` where the nearest point has no place**, at any scalar. Two things answer for it: the lost point is counted by itself, and no tie is pruned by it.
- **The segment's end is read as `x1`**, and not as `x0 + (x1 − x0)`, which over a box is as wide as both ends together. One function takes a parameter to a place, so the two stay of one piece. `Round::lowest_on` has the same expression; it reads both ends by themselves beside it and is not on this route, so it is left.

`past_lost_roots` now says why it answers for every place that is lost: outside the material a least at a lost nearest point, inside it a least at a lost tie, and no other.

## The document

| | main | here |
|---|---|---|
| leaves certified, of a budget of 64 | 58 | 26 |
| leaves refused | 6 | 5 |
| the drive | runs out | ends |

All five refused leaves stand within 1e-4·h of `s = −h/3`, where the gap is the asserted bound: a member on one side holds it and one on the other does not, so splitting closes in on that place and never settles it. Two stop at the depth cap of 24, three as slivers of `AssertionRead::Bound`. At each of the 26, the box's whole record equals three members'.

## A box against its members

480 boxes (360 at `Interval`, 120 at `Sym<Interval>` with a corner of the prism moving too), half-widths 1e-9 to 1e-3, one seed, main on the same draw:

| | main | here |
|---|---|---|
| left open | 304 (268 and 36) | 85 (78 and 7) |

- 219 close and none opens. What keeps the 85 is in band: `OffsetTie` 54, `Wedge` 29, `Plane` 1, `Arc` 1.
- 4,851 members under closed boxes: none outside the box's least, none refusing, none with a reading open.
- In 64 of them the member finds that the segment meets a piece where the box has no place for it. Their leasts are in the box's and their records the same.
- The box's least is main's at 379 of the 480. At the other 101 the end's own box moves it, by the last bits or to a narrower one: the first of them from 2.0e-11 wide to 5.7e-12.

## Changed answers

- **A segment exactly along an edge, at a point scalar, settles.** On main it is left open for the invalid margin; that a gap read there is too, I have by reading and not by a run. Of 4,800 level segments drawn at `f64`, 4,034 along an edge and 217 level with a face go from open to settled. The answer is right there because a piece level with the segment stands as far from all of it, so the ends read its distance: along an edge the least equals the least of 65 sampled offsets exactly, at all of them. The 131 still open have a tie in band, and are open on main.
- **Last bits.** Reading the end as `x1` moves 14 of 1,724 members' `f64` answers, and 14 of 57,552 of PR 11849's draws, by at most 1.1e-16. No verdict differs, with the step switched off so that there are verdicts to compare.

## Soundness

What the record no longer says, rows hold:

- `a_least_with_nothing_on_the_record_is_every_members`: the search above. Red where `past_lost_roots` forgets lost ties, at five of eight seeds; PR 11849's own search is red for that at all eight.
- `no_member_is_outside_the_least_about_a_lost_nearest_point`: ends in boxes that overlap in an L, so that a member cuts the corner. Red where lost nearest points are forgotten, at all eight. The body of PR 11849 said that this term has no geometric witness. The wide reading of the segment's end hid it.
- `a_member_that_cuts_the_corner_of_its_boxes_is_in_the_least`: one such member, pinned.
- `a_box_that_loses_a_place_leaves_its_members_record`: whole records against three members. Red with either of the two causes above put back.
- `an_exact_segment_at_a_moving_edge_keeps_its_ties`: 60 such boxes in the draw, and none goes from settled to open.
- `a_segment_level_with_a_piece_reads_its_least`: the answers that change, at a point.
- The document's row also holds that the drive ends.

A member other than the witness that refuses under a closed box would not be seen by the drive. None did in the draws. The witness itself is evaluated, and what it leaves open is on its record.

## Tracker

No row is closed. `a-corner-typed-in-rounded-coordinates-reads-off-its-line-by-the-square-of-the-box` has today's figures: ±1e-3 m takes 128 leaves for one corner, and none of the readings it named is in the way. `a-window-at-an-edges-end-is-never-put-in-order-with-that-end` is new (P3).

## Verification

- Hosted, `topo` and `editor-core`, fast sets, on f42d9d7a2f0: 11,176 of 11,177 at each of the default ε, 1e-6 and 1.37e-12 (52155457623, 52155525441, 52155527860). The one red is `refusal_concision_chains::every_node_refusal_renders_within_the_budget`, which main had and has mended.
- Hosted, default ε, slow rows too, on 45c7e9af194 with main merged: the rows of `link::`, `a_links_least`, the gaps, the clearances and `refusal_concision`, 650 of 650 (52160282224). The head after it changes one time in `.config/nextest.toml`.
- The ten rows of `a_links_least_covers_a_root_its_box_gives_no_place`, each alone, at 1e-6, 1e-9 and 1.37e-12: green. The new ones take 0.07 s or less, but for the search, 1.3 s, in the slow set. The document's row takes 2.1 s, in the slow set.
- Three rows were changed because they read the link's own text or record: `the_link_decides_only_through_its_doors`, `at_f64_no_decision_is_asked_for_a_tangent` (it asks the reading and not the door), and `each_lost_root_takes_the_least_down_by_its_own_term` (its comment).
- No test outside `link.rs` and its rows names one of these readings, by a search of every crate, the demos and the tools.
- All 87 scripts of `scripts/gates`, `scripts/doc-gate.sh --workspace-pass`, `scripts/work.py lint`, and clippy on `topo` with all targets.
- Not run yet: `the_lanes_record_alike_at_the_nominal_interval` by name with its slow rows (52155523032 is queued) and the tour's `lanes_at_the_nominal` (building). Both follow as a comment.
