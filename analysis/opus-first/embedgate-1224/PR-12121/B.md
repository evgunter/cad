# Review B
**Verdict: APPROVE-WITH-FIXES.** At the frozen head I found no body that tier 3 passes, has two faces more than ε past each other, and is certified. The change closes what it says it closes. The fixes are to text, one duplicated reader and one flag that nothing reads.

I ran everything from one scratch build. The mutants were switched at run time. "Ends off" is the head with `EdgeEnds` counting nothing. It stands in for main; I did not build the merge base.

## My oracles

| Oracle | Head | Ends off |
|---|---|---|
| **Slab bodies**: 160 random draws at each ε (six panicked while being built). Arc slips up to 0.95 ε; as built, turned, and turned 10 units out; plane and round ridge | None certified past ε, at 1e-9, 1e-6 and 1.37e-12 | At 1.37e-12, certifies up to 1.24 ε |
| **Two flat wedges at a vertex** (hand-built faces, 2,868 separable, 93 past ε under every plane), both orders | 1,811 certified, 4 of them past ε, worst 1.21 ε | 2,314 certified, 41 past ε, worst about 1.5 ε |

The two orders never disagreed. The wedge counts are the same at all three ε.

## Findings

**MINOR 1. Certified in pieces, a pair can be past ε in every single direction.** `injective.rs:29953` (`cut_apart`), `:30185` (`read_apart`). Sure; demonstrated on hand-built faces, not on a body.
- Four wedge pairs are certified at 1.01, 1.02, 1.03 and 1.21 ε. I recomputed each least overlap over the whole cone of parting planes.
- The trace shows each cut into two pieces a face. The four piece pairs are read under four different planes, each within ε.
- This may be sound by the rule "each piece pair under its own separator", and ends off is worse. But the README says one distance for the pair, "read the way that is least", and this is not that.
- Neither the README nor the arms table says that the distance is held once per piece pair. Say so, or put it in the class row.

**MINOR 2. "1.9 ε past each other" overstates the slab.** `corner_gap_rows.rs:229-230`, the PR body's table, the tracker row. Sure; computed from the fixture's geometry.
- `arc_of` moves the circle by 0.95 ε, but the edge's end is the unmoved vertex projected onto it. So it lands short, and off to one side.
- The least overlap in the plane is 1.40 to 1.89 ε over the eight shapes. "0.45 each" is 0.66 to 0.89 ε, not 0.9.
- The refusals are still right, since all are past ε. The accepted side is tested less near the limit than the text says.

**MINOR 3. The cost to pairs within ε is not stated.** `injective.rs:30241`. Sure; demonstrated on random slipped wedges.
- With the ends counted, 503 more wedge pairs are refused, and only 37 of those are past ε. About 466 have a parting plane within ε that is not the one asked.
- 92 more pairs that some plane parts within 0.05 ε are refused.
- The README's *Not yet* names the cause (the plane is not the least one). The body should say that this PR makes it bite more often.
- The draws are harsh, with ends up to 0.9 ε off. No sound body I ran was lost.

**MINOR 4. The unread-end flag changes nothing.** `injective.rs:30263`, `:30362`. Sure; demonstrated.
- `OneSpread::Unread` from an end and `Within` both part. `slipped_apart` looks only for `Past`.
- Counting an unread end as read left all 10 of the PR's rows I ran green, and all 150 tests in the neighbouring modules.
- `past` and `with_ends` drop the flag, which is therefore harmless: the concession is main's.
- An edge with no carrier (`r.over()` is `None`, `:30403`) is skipped without even setting the flag. By inspection that is only null scaffolding.

**NOTE 5. The `away` rule is safe only because of tier 3.** `:30362`. Likely.
- At function level, ends up to 2 ε past each other count for nothing once the vertex is stored more than ε off the separator.
- I tried to plant it with a chain of two collinear edges, the second 0.6 or 0.9 ε off the first, and the vertex 1.5 or 1.8 ε off. Tier 3 refused every one: `JoinableVertexAtRest`, `MergeableFacesAtRest` or `JoinUndecidedAtRest`.
- By inspection, every other separator I read holds its shared vertex within ε. The comment gives a different reason and should give this one.
- The PR's row at 1.2 ε puts an end 2.15 ε from its vertex, which no tier-3 body can have.

**NOTE 6. The table of arms leaves some out.** Sure; by inspection.
- `flat_walls_part` (`:30662`) signs corners. It reads every line edge's end itself, so it is sound.
- `joint_box` certifies by the joint concession.
- `one_spread` returns before asking the ends when a face's zero has no value (curved graph, row, torus under a sphere). The tracker's table has that line. The body has it only under "Not yet".
- The quadric and the pencil are both named in the class row. The pencil's entry rightly says that no body was built.

**NOTE 7. Order two holds.** Likely; by inspection, not planted.
- The ends' share is beside the sum, not in it. It is at most ε·√(2εκ), about 0.005 ε at a 0.1 mm radius and ε 1e-9.
- The zero's own offset is in the sum.

**NOTE 8. Direction and tie.** By inspection.
- For the sphere, cylinder, torus and cone carriers, `ψ/|∇ψ|` is a distance, so `past` is a distance too, and `ended * grad / grad` in `beside_into_corner` is consistent.
- In the tie, `level`, `level_at` and `miss` are the fields that place the vertex. An error along the ray enters only times a slope.

**NOTE 9. Valid bodies.** Demonstrated.
- The unslipped slabs give the same verdicts with ends on and off at 1.37e-12, out to 100 units. Two of eight are refused at 100 units either way.
- 13 of the 160 slipped slabs are refused at 1.37e-12 with the greatest reach under 0.98 ε. The same 13 are refused with ends off, so they are not this PR's.
- I found no modelling step that beats the 0.41 ε in the body.

## Rows and mutants (at 1e-9)

| Mutant | Rows red, of the 10 I ran |
|---|---|
| Ends off | 8 |
| One face's ends only (in `one_spread`) | 4 |
| `past` always zero | 3 |
| `away` rule off | 1 (`a_spread_takes_in_the_ends…` alone) |
| `away` always on | 7 |
| Tie reads no ends | 2 |
| Unread end counted as read | **0** |

- `corner_gap_rows` passes at 1e-6 and 1.37e-12, and three of its four rows go red with ends off.
- **The strip row cut to four fifths is a repair.** Its old slips were 1.17 ε past, and the new sibling row keeps that as a refusal. The refusal asks one of the five old places; the other four are asked nowhere at the old size.

## Ratings

- **Idiom and structure: 3.** One reader serves every arm, but it copies an existing one, and its flag is dead.
- **Test quality: 4.** Each arm has a row that goes red for its reason. The unread end has none, and the slab's sizes are misstated.
- **Honesty of docs and comments: 4.** The gaps are named and tracked. The 1.9 ε figure and the table of arms need correcting.

## Style

- **Q1, matters most, sure:** `edge_ends` (`:30394`) repeats the inner closure of `ends_apart` (`:29003`) almost line for line: the `plane_chart` or image choice, `chart_curve`, the loop over both ends and the same match. They already differ where nothing reads: one falls back to the carrier, the other gives `None`. `joints_at` (`:29168`) and `wall_at_its_ends` are two more readers of "where an edge ends at a vertex". This is a class, so sweep it.
- **Q2, likely:** the doc on `EdgeEnds` keeps a hand-written list of the arms that ask. The tracker and the PR body carry the same list, and nothing enforces it. A new arm will be missed as these were.
- **Q3, sure:** the `Unread` path has no test that can fail (MINOR 4).
- **Q5, sure:** `OneSpread::Unread` now has two meanings, a zero with no value and an end with none, and callers cannot tell them apart.
- **Q7, likely:** `tied_parted` now takes eight arguments under an `allow`. `graphs_part` hides the same growth in a tuple. About 20 test calls spell `&[EdgeEnds::none(), EdgeEnds::none()]`, so a pair type would remove all three.
- **Q7, unsure:** `EdgeEnds { of: Option<…> }` has its `None` for tests only.

Questions exercised: Q1, Q2, Q3, Q5, Q6, Q7. Q4 and Q8 only in part.

## Not checked

- The merge base itself, sweep, editor-core, step-import, and the 426 slow tests the body says are still running.
- Item 8 on a sphere, on two cylinder faces, or on a face with three edges at the vertex. My slab's cylinders are its side walls, and the faces asked are planes.
- Item 5's cases by running: an image on another lift, a closed or twice-used edge, a pole. By inspection I saw no wrong end, but I am unsure about a closed spline chart.
- A fillet chain or a shallow cut (item 9).

The clone is back at the frozen head.
