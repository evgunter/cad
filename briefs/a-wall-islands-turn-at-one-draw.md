# A wall island's turn at one fuzz draw

Row: `work/scalar/a-wall-islands-turn-is-read-where-a-movement-within-epsilon-turns-it-over.md` (P1, E). Common brief: `briefs/implementer-common.md`. Branch: `scalar/a-wall-islands-turn-at-one-draw`, from main.

## What there is

`loop_winding::wall_rows::no_movement_within_eps_turns_over_an_island_that_is_read` (`crates/topo/src/loop_winding/wall_rows.rs`) fails on main at `CAD_FUZZ_SEED=0xed2edf4013183b6f CAD_FUZZ_EFFORT=1`. The reader answers the turn of an island on a cylinder's wall, and one of the six drawn movements within ε turns it over. The row's claim is that no such movement exists where a turn is read. So one of two things is false:

- **the reader's proof** (`loop_winding/wall.rs`, module doc, and `loop_winding/turn.rs`): it answers past what it proves. That is a live wrong answer, since a loop's turn is what check 6 and the joins stand on. DESIGN `[topology.operators]`, "Which way a loop turns", has the promise;
- **the row's movement** (`moved`, `still_turns`): what is drawn is not a movement within ε of what the reader was given, or the sampled polygon that it judges is not the loop.

## What to do

1. Reproduce it alone, print the island, the movement and the measure that the reader decided on, and say in the row which of the two is false, with the numbers. An island on a radius of 34ε with two corners 15ε apart is small enough to do on paper: how far a point inside stands off the loop on the wall laid out at `c` of its size, and what the movement does to it. Take care with the 2ε that a vertex may already stand off the wall, with the closing chord (is it moved with the feet, or left?), and with a point of the sample that lies between two vertices.
2. Mend the false one, at its cause. If it is the reader: which step of the proof in the module doc fails, and does the planar reader (`turn.rs`), which has the same shape of proof, have it too? Then a row that is red before, stated and not drawn. If it is the row: the smallest change that makes the movement what the doc says it is, and say how many draws of the old one were not. In either case leave the seed's island in as a stated case.
3. Then draw widely: 100 seeds of that row and of its planar sister (`turn_rows::no_movement_within_eps_turns_over_a_loop_that_is_read`), at each of ε 1e-6, 1e-9, 1.37e-12, in the release profile if that is quicker. One red draw in four runs of the suite means that there may be others of another kind.

If it is the reader and the mend makes it refuse more, count what is newly refused over `topo`'s and `sweep`'s fast sets, and tell me before you go on: a refusal that a normal body meets is worse than most things that this could cure.

## Size

The row says E. If the reader's proof is what fails, it is not: say so, and I class it again before you build.

A draft PR at the first commit that is worth one. In its body: what was false, by which numbers, and what moved. The row is closed by this PR, so write its closing section. Report the number and the head without waiting for long runs.
