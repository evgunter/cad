**Verdict: APPROVE-WITH-FIXES.** I found no wrong certificate, by inspection or by run. The fixes are to tests and docs: the stage's must-refuse side is guarded by one unit row with hand-fed ties, and one listing is now stale.

Frozen head 5296bcd1ffe. All paths are `crates/topo/src/injective.rs` unless given. Mutants were switched at run time in one build; the tree is restored and clean.

## Findings

**MINOR 1. The must-refuse half of the ledge body never reaches the new stage** (`crates/step-import/tests/an_edge_back_within_the_band_of_a_face_it_left.rs:1040-1045`). Sure, demonstrated.
- All five tilts refuse `TangencyUnread` between faces 1 and 4, edge 1 (`unread_tangency`, older code).
- The refusal is word for word the same at head, with both parts switched off, and with the stage asking no facts (1e-9, traced; the last passes at 1e-12 too).
- The trace shows the stage certifying nothing in any tilted body.
- `read.is_err()` takes any error, and at 1e-12 the import refuses first, as the comment says.
- So "Red if the rim's bend alone answers for the dip" is not shown by any mutant here.
- I built no body that reaches the stage and must refuse on its facts. The unit row `a_ledge_over_a_wall_hung…` (41640) is the only guard, as the PR's mutant table says.

**MINOR 2. `departure`'s list of separators is stale** (25732-25775). Sure, inspection. It calls itself "the one place they are listed" and says "a carrier parts the pair only where it signs every piece of the other face". The new stage (26573-26609) does otherwise and is not listed.

**MINOR 3. Two of the stage's preconditions cannot fail** (26582-26585). Sure, inspection and run.
- `node` is `shared_node`, which goes through `vertex_alone`, which needs `near.edges` empty.
- With no near edge `classes` is empty, so `creased` is vacuously true.
- With `creased`, `near.edges.is_empty()` and `two` all removed, topo's lib fast set at 1e-9 is unchanged.
- `two` is needed in principle but no row guards it. A face against itself has no sine off its own carrier, so nothing is set aside today.

**NOTE 4. The stage also frees the ledge against the cone.** Sure, traced. Each building ledge body has two pairs certified by the stage, (1,4) and (1,13): the wall and the block's conical underside. The PR body names only the cylinder. A cone's side is not read (`OnCarrier::outside`), so it rests on ties alone. No unit row covers a cone here.

**NOTE 5. A fact of the end no longer asked is no longer consulted.** Sure, run. In the unit fixture, the good tie on edge 3 plus a contrary tie on edge 2 certifies both orders. That is correct by the design, since a plane parts that piece, and such a tie cannot exist on a real body.

**NOTE 6. The ledge body refuses at some drops between those tested.** Unsure whose. It builds at 30 ε and 1e4 ε but refuses at 300 ε (1e-9), and refuses at 30 to 1e4 ε at 1e-12. These are false refusals, not regressions: the base builds none of them.

**NOTE 7. `InjectiveRead::Corner` gains an unlisted use** (25038-25042; enum doc ~525-539; `docs/predicate-dimension-audit.md:870`). Likely, inspection. The new sign of `ray·way` decides which facts are asked; neither listing names it.

### The claims
1. **`toward` names the way: holds.** Inspection. `p.leaving(away)` is the chart derivative along the tangent side, enclosed over the whole rectangle. An edge inside the piece can read against only in a skew piece and nearly along the across side, where it leaves the surface at about the across sine that `parts` decided. A curve keeps `None`. Negating it, or taking the other axis, turns the ledge row red.
2. **Against off enclosures: holds.** An undecided way is asked (row red under that mutant). No band is used; a ray near 90° has no way decided and is asked.
3. **Coverage: holds.** Inspection. With no edge left on its way a piece is not held. A dropped edge's piece must be set aside on its own facts or parted pair by pair.
4. **The new stage: sound as far as I can see.** Inspection. The piece is read against the whole carrier over its whole rectangle, and all of the other face lies exactly on its carrier, so a part that returns is covered. The pit and step bodies answer the same with the change off, at 1e-9 and 1e-12.
5. **One concession per pair: holds.** Inspection. Concessions are per pair of pieces, so none sums.
6. **Preconditions:** see MINOR 3.
7. **Bodies that must refuse.**
   - Unit fixture, both orders: rim tilted toward the ledge, dips 0.1 ε to 1e6 ε at radii 0.01, 1 and 100, all refused. Ledge on the wall's inner side with seven tie sets at three radii, all refused. A tie under about 3 ε of sagitta, or a wall of radius 1e8 or more, refused.
   - Body: tilts toward the ledge from 0.1 ε to 1e5 ε refuse at all three ε (see MINOR 1). Turned away, it refuses at small tilts: under 30 ε at 1e-9, under 1000 ε at 1e-6.
8. **Cost: none measurable.** My 14-body tilt run at 1e-6 took 882 s with the change and 881 s with it off, side by side.
9. **Rows:** the PR's mutant table reproduced at 1e-9.
   - Every end asked: both unit rows and the ledge body go red.
   - An undecided way dropped: the corner row.
   - Stage off: the ledge unit row and the ledge body.
   - Stage without facts: the ledge unit row only.
10. **Runs.**
    - topo fast set at 1e-9: 5,026 lib + 1,148 integration = 6,174 run, 10 red, all in the census.
    - lib at 1e-6 and 1e-12: one red each, the same census one.
    - Ledge body builds at all three ε, and fails with the change off at 1e-9 and 1e-12.
    - `work.py lint` passes. The README section needs no change.

## Ratings
- **Idiom and structure: 3.** The stage repeats the carrier arm's order-two reading, and carries dead guards.
- **Test quality: 3.** The unit rows are sharp and go red both ways. The body's refuse half guards nothing new.
- **Honesty of docs and comments: 4.** The PR body's numbers and mutants reproduce. One stale listing, one unshown "Red if".

## Style
- **Q1, matters most** (26400-26407 against 26587-26594). The `off` closure is a second spelling of `side_of`'s order-two fallback. Nothing ties the two. Sure.
- **Q3.** MINOR 1. The class is body rows that assert a refusal without naming it. This file's `walked_out` helper exists for that and the new row does not use it. Sure.
- **Q3** (41583). The corner row hands `held_to_facts` hand-made ways, so `tangent_at`'s own assignment at 24500 is guarded only through the ledge row. Sure.
- **Q4** (`held_from_apex`, ~24400). It still asks every edge at the vertex. I could not tell whether the same end-outside-the-corner refusal exists there. Unsure.
- **Q5** (24440-24442). `Tangent::toward` is documented as the way from the vertex. It is the unnormalised derivative hull over the whole piece. Safe, but not what the words say. Sure.
- **Q6.** The curve-through-a-vertex gap is disclosed and filed P1. The row closed here says how its must-refuse cases are kept. Fine.
- **Q7** (25017, 26584).
  - `held_to_facts` takes `(side, toward)` as a tuple taken apart from a `Tangent`. I would pass the `Tangent`.
  - The stage recomputes `parted` for pairs `every_piece_pair` has just read.
  - The dead guards are in MINOR 3.
- **Q2, Q8.** Read `first_order` whole and the presentation docs. Nothing further.

## Not checked
- `sweep` and `step-import` fast sets, the fourteen tests, the two-arc split mutant, the boss tests, the carry lane's eight poses.
- topo's integration fast set at 1e-6 and 1e-12.
- Spline or skew-chart pieces in a run. Claim 1 on those is inspection only.
- A body that reaches the stage and must refuse, a "wrong sides" body, and the two-face order at body level. Unit fixture only.
- Clippy, the gate scripts, the docs build.
- The 1e-6 mutant runs of the PR's three bodies: cut short. Unmutated, all three pass at 1e-6.
- Whether Ev ratified any text touched. I did not read the commit log.
