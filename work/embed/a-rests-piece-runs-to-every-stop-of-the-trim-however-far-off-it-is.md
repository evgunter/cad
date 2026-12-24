---
id: a-rests-piece-runs-to-every-stop-of-the-trim-however-far-off-it-is
kind: issue
title: A piece of a rest starts a near run to every stop of the face's trim, however far off the stop is, which is most of a rest's time beside a curved trim
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P1
cost: M
pr: 10325
branch: embed/a-piece-reads-the-stops-near-it
---

**Review tier: single, full, letter M** (EMBED orchestrator, 2026-12-23,
before any draw): a stop dropped wrongly is a silent wrong side, on a short
argument by a certified bound.

**What happens.** `by_feet` (`crates/topo/src/clearance/part_distance.rs`)
cuts the rest of an edge into pieces and asks of each whether a set of the
face's carrier about it lies on one side of the trim. For that,
`clears_every_stop` (`crates/topo/src/cell_region.rs`) starts a near run
(`geom_brep::NearRun::of`) from the piece to every stop of the trim, its edges
and its vertices, however far off each is.

**Measured** by the rest ask's lane, on a tree with every lane's head
(`embed/rest-ask-scratch`, 8456a444b4):

| | ellipse beside a cylinder (`cutaway_above`, 1 of 16) | spline beside a cylinder (a drum pair's union, 1 of 32) |
|---|---|---|
| the rest | 0.171 s, `Clear` | 2.40 s, `Clear` |
| its run to the trim as a whole, first | 130 cuts, 0.017 s | 66 cuts, 0.21 s |
| `by_feet` | 83 pieces, 0.153 s | 45 pieces, 2.14 s |
| cells of the face | none | none |

By stack samples of the drum, `clears_every_stop` is 68%: the runs' starts 44%
and their steps 24%. Only the end that a rest leaves from is near the face: 1
place of 33 along these is within ten bands.

## Built (2026-12-24, `embed/a-piece-reads-the-stops-near-it`)

`clears_every_stop` had two costs, and each is mended in it, for every caller.

- **Far stops.** Of 8,122 runs on the drum pair's 56 rests, 7,650 cleared, and
  5,448 of those were to a stop at least sixteen times the piece's half
  length away. A stop is now asked first of the ball about the piece's middle
  that holds the whole set (`cell_region::NearPiece::ball`), by the test a
  cell's ball asks of it (`clear_of_stop`), and is run to only where that does
  not clear it.
- **Stops that cannot clear.** The other 472 runs spent 7,964 cuts, half of
  the runs' time. A point of the stop had been found too near, but the exit
  compared the far end of its distance with the set's reach and left out the
  stop's error, so a box of feet, as wide as its piece is thick, ran to the
  budget or the floor. A run now ends at the first point found that does not
  itself clear, by `stop_clear`: the stop's own distance is no more than it.

**After**, with the rests asked (`embed/a-piece-reads-the-stops-near-it-scratch`,
opt level 1), the two builds side by side:

| | before | after |
|---|---|---|
| drum pair, one order: runs, cuts | 8,122, 9,840 | 224, 0 |
| its `by_feet`, over 56 rests | 34.5 s | 8.4 s |
| its slowest rest | 3.6 s | 0.91 s |
| the two cutaways: runs, cuts | 14,686, 28,296 | 924, 916 |
| their `by_feet`, over 888 rests | 4.8 s | 1.1 s |
| `cutaway_above`, whole (0.33 s with no rest asked) | 3.3 s | 1.3 s |
| `cutaway_below`, whole (0.51 s) | 3.4 s | 1.4 s |

**No answer moved on the sets compared.** Both forms were asked of every set
in one build, rests asked: 396,751 sets over `topo`'s 5,157 lib rows and 53,071
over the tour's 84 bodies. All agree. That is of the sets compared: the ball may clear a stop that
a run gives up on at its budget, so on another body a set left undecided before
may clear. The review of PR 10325 found such sets by fuzzing (a short arc
against a spiric stop at the band; 317 of 18,000 sets at wide bounds), and none
cleared wrongly.

**A straight piece beside round holes.** A conic's cover's distance costs more
than a run to it from a straight piece, so the ball, asked by the cover alone,
took 1.3 to 2.3 times as long as no ball there. A conic is asked first off its
middle point (`containment::conic_floor`). A plane face with 60 round holes and
a 2 m segment over it, stops already started, opt level 1, over the time with
no ball (circles; ellipses are within 0.1 of them):

| the segment cut in | the ball by the cover alone | off the middle point first |
|---|---|---|
| 1 piece | 2.32 | 2.35 |
| 4 | 1.46 | 0.45 |
| 16 | 1.30 | 0.08 |
| 64 | 1.28 | 0.04 |

One piece as long as the plate clears no hole by its ball, and pays 3.8 ms more
for all 240 stops, once.

**Where the runs are still made.** The ball is as wide as the piece is long,
so it saves least where the stops stand close together beside a long piece.
Of the stops asked of it on the tour, these still started a run: `chute` 396 of
544, the coil `spring` 698 of 1,440, `bracket` 112 of 400; against 1,152 of
7,200 on a heat sink and 456 of 11,260 on `cutaway_above`.

**What it does not mend.** Three small pipe elbows, turned: one goes from 2.6 s
to 1.2, and two stay at 6 to 7 s. Their slow rests start no run. They lie on
the other face's torus and are cut to 1,024 pieces by the part's own distance,
for the reason in
`a-pieces-farthest-from-its-own-carrier-is-read-loose-in-the-pieces-length`.

Rows, in `cell_region::margin_rows`:
`a_run_starts_only_at_a_stop_beside_the_piece` counts the edges a run starts,
and `a_stop_is_dropped_off_a_middle_past_every_term_of_the_bound` is red where
the bound leaves out the piece's half length, the set's reach or the stop's
error. `a_run_is_cut_while_a_cut_may_clear_its_stop_and_no_longer` holds the
run's loop from both sides: an arc that clears only once its run is cut, and a
segment within a stop's error, given up in a few cuts and not at the budget.
`a_wide_vertex_is_cleared_by_the_callers_own_distance` holds the order: the
caller's distance is asked of a stop before anything else is.
