

**Verdict: APPROVE-WITH-FIXES.** No certificate for a crossing pair was found, by argument or by run. The fixes are to prose: the PR body and two comments claim more than the code does.

Frozen head `a3ee83e`, merge base `5ab24b0`. Scratch tests and a run-time mutant switch were built once into topo and sweep, then reverted; the clone is clean at the head. Sweep was built because the re-pinned rows and whole bodies could not be asked otherwise.

## Falsification

1. **The argument holds** (inspection, sure). `Psi::Graph` is a function of all space: past its piece `γ` is run on with slopes inside `slope`, and the rate is read with that one enclosure over the whole rectangle (`injective.rs:22594`, `leaves_by` at `:24004`). So each sign is over the whole rectangle, across the carrier's lap and past the edge's end. The sign rests only on the side really lying on the carrier over the piece, which `Along::under_graph` (`:5218`) decides exactly as for one shared edge.
2. **"On the edge the graph lists" holds** (inspection, likely). `zero_of` (`:10986`) names a `Zero::Side` only from a clip that is not open and whose every edge is shared; two shared rims on opposite sides refuse `Local`. A clip holding both edges lists both, so it is not one edge and gets no graph here.
3. **Concession** (inspection, likely). `ψ∘Φ` grows strictly from the side, so the ε strip lies along the listed edge only. Nothing is conceded at the other edge unless a whole face lies within ε of the graph. The two faces' concessions add to 2ε, as with one shared edge.
4. **No crossing pair certified** (run).
   - At the reader: 840 sphere-against-torus asks, with spheres through both rims and spheres through the top rim that cross a half. 480 were parted; a sampled truth check found none of them crossing.
   - The six `Along` shapes (`whole`, no params, not `on_edges`, `open`, `stops`) squared, at six reaches: nothing parted past a quarter turn.
   - Whole bodies: round, lens and crescent tubes at 1e-2 and 1e-4, as built, turned and mirrored, read `Embedded` or `Budget(Pairs)`, never `Crosses`; the last three profiles of the list were not reached.
   - I could not build an invalid body with two shared edges through sweep's doors; two arcs through two points do not cross.
5. **Order holds** (inspection, sure). The new edge is the last `or_else` (`:27976`). `pieces_parted` asks planes, then graphs with `||`, then `tied_apart`, which only reads a vertex shared alone. No earlier reading changes and nothing is hidden.
6. **Cost**: not measured by me. The lens tube made zero offers and its split counts were identical on and off.
7. **Rows go red** (run).
   - The reader row is killed by all three mutants (none, either, first).
   - The new sweep row reads 1,283 / 1,419 / 4,739 / 4,995 splits and goes red with the change off (21,587).
   - At ε 1.37e-12 both re-pinned rows pass, and with the change off both fail on `Budget(Pairs)` at `Interval`.
   - At the default ε the two re-pinned rows pass on and off, as expected.

## Findings

- **MINOR — the PR body and the sweep row's doc read as "thin tubes"; only the round one is reached.** Sure, demonstrated. A lens-section tube (bulges 0.3/0.3 or 0.05/0.05), also two torus faces sharing both rims, takes 21,491 splits at 1e-2 and refuses `Budget(Pairs)` at 1e-4 in every pose. The crescent tube (1/−0.5) refuses at 1e-4 too. An open row, `work/embedwalk/a-thin-curved-sliver-holding-both-shared-edges-…`, looks like the same class; the PR links neither.
- **MINOR — `graphs_of`'s header is stale.** `injective.rs:27794` still says "one shared edge, or two that are arcs of one circle". Sure, inspection.
- **MINOR — a comment states a condition the code does not test.** `:27964` says "where the two are no one circle"; the code tests only that `seam_of` is `None`. Two arcs of one circle, each face listing one of them, get the new graph too. That is sound, but not what the comment says. Likely, inspection.
- **MINOR — "So it parts only what stays near the named rim" is the torus's fact, not the rule's.** `:27868–27880`. A sphere-zone cell holding the second rim in its interior is parted from a torus cell, truthfully. The true general sentence is the one before it. Sure, demonstrated.
- **NOTE — membership is by key alone.** A hand side keyed to the top rim but lying on the bottom one is parted `(true, true)`. No value is read under the graph; this predates the PR. With two rims a tube's width apart, the key is all that tells them apart. Sure, demonstrated; no presentation that builds one was found.
- **NOTE — the "either" and "first" mutants die only on "graph offered", never on "parted".** The agreement test in `one_side_edge` is a cost and liveness guard; `On::holds` carries soundness. Its doc does not say so. Sure, run.
- **NOTE — the "turned" split counts in the PR table differ by 8 from the row's own turned pose** (723 / 1,427 / 4,987 against my 715 / 1,419 / 4,995). Probably another turn. Unsure.
- **NOTE — a closed row's evidence is only partly pinned.** `a-thin-rod-a-hundred-units-out…` is closed on a measurement of whole, 100° and 170° rods. Only the 100° rod at 1e-6 is pinned (the row's 170° is at 1e-3). Likely, inspection.
- **NOTE — `a_thin_tube_turned_off_its_stored_pose_is_embedded` now pins the torus's refusal below ε 1e-9.** It spends the whole pair budget at both scalars: 485 s for the two re-pinned rows together in my debug build at 1.37e-12. Its name says "is embedded". The refusal is disclosed and filed.

## Ratings

- **Idiom and structure: 4.** Twelve lines and one `or_else`, placed where the earlier choices already chain.
- **Test quality: 4.** The reader row dies under every mutant and both orders are asked. The rows that should offer no graph assert only `(false, false)`, and the sweep rows cover the round tube alone.
- **Honesty of docs and comments: 3.** The argument is right and the limits are mostly disclosed, but one header is stale, one comment misstates its condition, and "thin tube" overreaches.

## Style

- **Q1 (most important).** Three closures in `graph_pieces` and `one_side_edge` (`along`, `past`, `edge`) each spell "the one edge of an `Along`". Likely.
- **Q2.** Sixteen lines of doc defend thirteen of code. One sentence in it is enforced by nothing: "Were the other edge in both rectangles…" holds by the mathematics up to ε, and no check asks it. Unsure.
- **Q3.** Exercised with the mutants; see the NOTE above.
- **Q4.** Searched for prose that relied on "two shared edges, no graph": only the header at `:27794`.
- **Q5.** The row name above.
- **Q6.** The 189 s to 210 s cost and the split tables have no register. Only "< 8,000 splits" is pinned. Likely.
- **Q7, Q8.** Nothing further.

## Not checked

- The cost claim, and the PR's 152 asks.
- The cuts, and tubes at 1e-5.
- Topo's suite beyond the two rows, clippy, and the gates.
- Spline shared edges, cone and taper walls, and seam pairs through a body.
- Three profiles of my own list (1/−0.99, 0.5/−0.45, 3/…), which the usage pause cut off.
- Any merge with a later main.
- Whether the torus row was red at the merge base at 1.37e-12; with the change off the rod fails that row first.
