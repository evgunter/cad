---
id: a-wall-islands-turn-is-read-where-a-movement-within-epsilon-turns-it-over
kind: issue
title: A wall island's turn is read where a movement within ε turns it over, at one fuzz draw
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P1
cost: E
---

`topo`'s `loop_winding::wall_rows::no_movement_within_eps_turns_over_an_island_that_is_read`
fails at one drawn seed, on main `e9f793988f` too:

```
CAD_FUZZ_SEED=0xed2edf4013183b6f CAD_FUZZ_EFFORT=1
```

At ε = 1e-9 the island has two corners `1.5e-8` m apart, edges that swing
`1.07e-7` m and `0.96e-7` m to one side of them, and a radius of `3.4e-8`.
`island.read` answers its turn, and one of the six drawn movements within ε
turns its points over. The row's claim is that no such movement exists where a
turn is read, so either the reader answers past what it proves or the drawn
movement is not one within ε. I have not looked into which.

It came up as a random seed in one of four runs of topo's fast suite, on PR 10798.
Any PR's run can draw it.

## Closed: the row's movement was false, and the reader is right

The row moved the loop's sample, 24 chords an edge, and not the loop. The seed's
island is a pair of crests on a wall of 34.3 ε that rise 107 ε and 96 ε over 15 ε,
and bend within about a quarter of ε at the top. Laid out at `c` of the wall's size:

| Chords an edge | The deepest point found stands off the loop by | The worst movement by 0.999 ε |
|---|---|---|
| 24 | 0.987 ε | turns it over |
| 48 | 1.022 ε | does not |
| 96 | 1.025 ε | does not |
| 3072 | 1.026 ε | does not |

So a point stands ε off the loop, which is what the reader's proof asks. The
chords cut the crest, and none stands ε off them. The movement itself is within ε
of the points that it moves, its closing's among them.

**Mended in the rows** (`turn_rows::turns_over`): a movement that turns the sample
over is carried on to the loop at 768 chords an edge, and is red only where it
turns that over too. The planar sister had the same fault by its construction. The
island is a case of its own,
`wall_rows::a_crest_sharper_than_its_sample_is_turned_over_in_the_sample_alone`.

**How often**: of 10 000 seeds at effort 1, the old wall row would have failed at 6,
each time in the sample alone, and the planar one at none. Neither row fails now
at any of them, half with ε = 1.37e-12 in the place of 1e-12.

**The rows still catch a reader that is wrong**, at 200 seeds each: with the
closing laid through the run's end the wall row is red at all 200, with the area
held against its sign alone both rows are at all 200, and with a point believed a
tenth farther off than it stands the wall row is at 77 and the planar one at 193.
Under the first fault 16 of the 200 are a movement's, and the others are the turn
read the wrong way at once.
