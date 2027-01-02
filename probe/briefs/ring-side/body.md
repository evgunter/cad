## Which side of a cut a ring is on is one question

A cut across a curved face walls a new face off it, and each ring that stood on the old face goes to one of the two. `path_ring_side` (`crates/topo/src/chord_join.rs`) reads which, by paths from the ring to the cut's edges, and the first path that decides speaks for the whole ring. A build at one value of a parameter decides by the first path. A build over a range may not be able to settle that one, and decides the same side by a later path. The readings of the paths it passed over stayed on its record, so the record differed from the one at each value with nothing left open, and the drive refuses such a leaf for good.

The record holds the side alone now (`RingPathRead::RingSide`), and not the path that gave it. "No side said" and "tied between two pieces of no width" are answers too, told apart by `RingPathRead::RingTied`.

- **The callers go on from the side alone** (READ): `rehome_rings` and `curved_ring_side`. No reader or row asks for a path's own readings on the record.
- **Why two paths of one ring agree** is the premise that `paths_rung` states. The ring does not cross the cut, so all of it lies on one side. The division that comes first holds that premise: it reads the ring's vertices and edges against the cut. Where a ring meets the cut at some values of the range alone, the division refuses with a reading left open, before the ring's side is asked. The function's doc says so now, and a row holds it.
- **Nothing checks that premise** in `path_ring_side` itself. A ring that did cross the cut would go by the first path that decides, and the shorter record no longer shows it. The function's doc says so.
- **A tie holds at every member, by geometry and not by a reading left open** (READ). Over a range, the paths left in band ahead of a tie are dropped. No path decides at any member there: where neither piece has width, the end of a path stands within the zero of a second edge, and `curve_face::cross` gives such an end the meeting that a run joins to it, however aslant the path. A meeting at an end says nothing. The review found that the doc gave a false reason here. The doc gives this one now.
- **What a path that passed leaves undecided stands beside the answer.** A row on a ball cut beside its seam holds it.
- **The two decisions have words** (`topo::decision_words`), for a side that turns between a leaf and its witness.

## Checked (MEASURED unless marked)

- **Seed 1555**, a block less a ball: the box and its three members record alike, 5,134 verdicts each. On main it was 5,391 over the box and 5,168 at each member.
- **`f64` bodies against main**, both operand orders, answer, counts of faces, edges and vertices, tier 3′ and volume: 4,000 readings over 2,000 drawn seeds, none differs. 12 readings, in 11 seeds, have a shorter record, by 34 to 1,944 verdicts.
- **New rows.** In `a_rings_side_of_a_run_is_one_answer_over_a_box`: seed 1555's scene, and a rod with an opening in its wall cut where the opening's edge is reached at some members alone, across the rod and along it (refused, open, the side not asked), beside one clear of the cut (built, nothing open). A capped ball cut within the zero of its seam, at twelve poses: the ring is tied at each, with its paths as shallow as a thousandth of a radian, and at one of the poses what they left open is kept. In `wall_ring_rows`: a ring beside a piece of no width, at `Sym` over boxes against members, for no side, outside and tied.
- **Mutants**, each red: the paths kept on the record, inside and outside said alike, tied said as unsaid, what was left open dropped beside an answer, and a meeting at a path's end let speak. The first three ran before main was merged in.
- **On this head, with main at 4687c92b08d merged in**: the three sweep rows of this PR, and topo's rows of `chord_join`, `ring_path`, `loop_side` and the recorded questions (228), at ε 1e-9, 1e-6 and 1.37e-12, all pass. The ring beside the seam failed at 1e-6 at first: its cap was shallower than the tolerance. It is scaled now. Clippy on topo and sweep with warnings denied, the 86 gates with `GATE_BASE`, fmt and the tracker's lint pass. The drawn comparison of 4,000 readings ran before that merge.
- **The review's own draws, before these fixes**: 1,113 seeds of rings on curved walls at `f64`, no body, volume or refusal changed; about 300 boxes against five members each, none of the 46 that certified parted. No ring on a spline wall was covered over a box.
- **Not run here**: topo's and sweep's whole suites.

## Also here

- The tracker row is closed: all four of its scenes certify, 1665 and 1973 by PR 11980. The table's end chord was only the first reading that differed.
- A new P3 row: a crossing at an edge's end reads differently by its chord and by its run where a trim edge stands in the band's gap. Nothing is known to reach it.
- A new P3 row from the review: which side of a division a ring is on is one question under three names, and the reader door has no `ask` that can abort.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWWaBbkTwr3QLie5Cwj
