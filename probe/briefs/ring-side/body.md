## Which side of a cut a ring is on is one question

A cut across a curved face walls a new face off it, and each ring that stood on the old face goes to one of the two. `path_ring_side` (`crates/topo/src/chord_join.rs`) reads which, by paths from the ring to the cut's edges, and the first path that decides speaks for the whole ring. A build at one value of a parameter decides by the first path. A build over a range may not be able to settle that one, and decides the same side by a later path. The readings of the paths it passed over stayed on its record, so the record differed from the one at each value with nothing left open, and the drive refuses such a leaf for good.

The record holds the side alone now (`RingPathRead::RingSide`), and not the path that gave it. "No side said" and "tied between two pieces of no width" are answers too, told apart by `RingPathRead::RingTied`.

- **The callers go on from the side alone** (READ): `rehome_rings` and `curved_ring_side`. No reader or row asks for a path's own readings on the record.
- **Why two paths of one ring agree** is the premise that `paths_rung` states. The ring does not cross the cut, so all of it lies on one side. The division that comes first holds that premise: it reads the ring's vertices and edges against the cut. Where a ring meets the cut at some values of the range alone, the division refuses with a reading left open, before the ring's side is asked. The function's doc says so now, and a row holds it.
- **What a path leaves undecided on the way to "no side said" stands beside that answer.** That is the reader door's own rule, and its row is `an_answer_past_an_undecided_reading_keeps_that_reading_on_the_record`.

## Checked (MEASURED unless marked)

- **Seed 1555**, a block less a ball: the box and its three members record alike, 5,134 verdicts each. On main it was 5,391 over the box and 5,168 at each member.
- **`f64` bodies against main**, both operand orders, answer, counts of faces, edges and vertices, tier 3′ and volume: 4,000 readings over 2,000 drawn seeds, none differs. 12 readings, in 11 seeds, have a shorter record, by 34 to 1,944 verdicts.
- **New rows.** In `a_rings_side_of_a_run_is_one_answer_over_a_box`: seed 1555's scene, and a rod with an opening in its wall cut where the opening's edge is reached at some members alone, across the rod and along it (refused, open, the side not asked), beside one clear of the cut (built, nothing open). In `wall_ring_rows`: a ring beside a piece of no width, at `Sym` over boxes against members, for no side, outside and tied.
- **Mutants**, each red: the paths kept on the record, inside and outside said alike, tied said as unsaid. One is NOT red in topo's rows: an undecided path dropped where no side is said. The door's row above is what holds that, and I found no scene that reaches it here.
- The new sweep rows at ε 1e-9, 1e-6 and 1.37e-12, clippy on topo and sweep with warnings denied, the 86 gates with `GATE_BASE`, fmt and the tracker's lint, all on this head. The drawn comparison and the mutants ran before the last merge of main and before a refusal was boxed for clippy.
- **Not run here**: topo's and sweep's whole suites. The rows of `chord_join`, `ring_path` and `loop_side` ran before main was merged in: 187 of 188 passed, and the one that failed was this PR's own new row, mended since.

## Also here

- The tracker row marks 1555 cured. The table's end chord was only the first reading that differed.
- A new P3 row: a crossing at an edge's end reads differently by its chord and by its run where a trim edge stands in the band's gap. Nothing is known to reach it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWWaBbkTwr3QLie5Cwj
