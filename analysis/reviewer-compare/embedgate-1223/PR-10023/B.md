Review report, PR 10023

**Verdict: APPROVE-WITH-FIXES.** I found no wrong certificate and no false crossing. The fixes are test gaps and stale or overstated text. Head 5f8d54dc29f.

## Correctness by claim

1. **Held (demonstrated).**
   - **Cones:** 70,000 random cone pairs at each of ε = 1e-6, 1e-9, 1e-12, both face orders, at the vertex and beside it. Floor spans ran from acute to 6.2 rad, with the slit unshared, shared or a tied pair. Slits and partners were nudged an ulp, 0.25ε to 50ε, 1e-3 and 0.1 off rims and rays, both sides, including the slit's ray past its end. Truth came from ray directions alone: 0 wrong certificates. The fuzz can fail: dropping one side of a two-way edge gives 206.
   - **Bodies:** 21 slits (inside, ending at or passing out through a corner from 1° to 89°, rim to rim, 0.5ε and 2ε off a corner), at all three ε. All 84 parts standing across the floor read `Crosses` at 1e-9 and 1e-12; so did every one read at 1e-6. So did every block whose footprint is in the face, 0.003 from the slit and astride it included.
   - The 2ε-off end refuses `Uncertified`.
2. **Held (inspection).** `boundary_of` does not lift a face where a slit's name is already held, so a name in `slits` is never also a loop rim. `shown_to_cross` and `passes` take only cells and trims.
3. **Held (demonstrated).** About 1,200 cut visits per ε were read, spans to 6.2831, 199 headings each: none left out. The other ~2,800 of 4,000 refused, mostly slits beside a rim.
4. **Held.** Unequal turns, the wrong half and the unshared edge all go red under mutation. More than two edges and opposite-running ties: inspection only.
5. **Held.** Each part is `o + s·a + t·b + r·c` with `b_z = −0.1`, `c_z = −0.3`, `a_z = 0`, so it meets `z ≥ 0` only along its edge. The pins pass at all three ε. `a_structural_refusal_at_an_end_stands` still guards its subject, by inspection.
6. **Held as behaviour (inspection), but untested:** finding 2.
7. **Mostly:** findings 1 to 3.

## Findings

**MINOR 1. The shared slit's use order is guarded only by a slow-set row** (`injective.rs:10379`, row at `:31284`). Sure, demonstrated. With the slit's two uses swapped, `a_slit_the_pair_does_not_share_is_left_out` stays green, while my fuzz gets 42 wrong certificates in 8,000 cases and a heading left out at span 5.48. The row tries only 141° and 180°, never a reflex corner. `record_ties`' slit row does catch it, but is in the slow set.

**MINOR 2. The lift's new walk facts have no row that goes red** (`clearance.rs:7595`, `:7598`, `:7621`). Sure, demonstrated on the rows run. These survive all of `record_ties` and `the_line_less_the_moved_bridge…`:
- not reversing a cut rim's pieces
- ignoring `turned`
- `tied: false` always, which is claim 6's guard

The first two also survive `an_edge_crossing_both_wedges…`. They look fail-closed (`held` must equal the uses), so the risk is lost certificates. For `tied` I did not establish the consequence.

**MINOR 3. Stale comment** (`clearance.rs:7543-7558`). Sure, inspection. It says a plane "refuses a rim of two (`present_plane`'s `segment`)". This PR ends that: an unshared slit is filtered out and a shared one is read by `two_way`. Its "no row reads differently with one use" deserves a recheck.

**MINOR 4. "The same bodies with a block … through the face … still cross" is overstated** (PR body; `work/embedgate/the-question-refuses-a-slit-whose-edge-runs-on-through-a-rim-vertex.md:38`). Sure, inspection. The through-the-face rows are the rim-to-rim body. "Partly over" has only the block through its edge, and "through two corners" (`record_ties.rs:1982`) has no crossing control. The claim is true: my probes ran those controls and they cross.

**MINOR 5. "Every other reader still gets none on a face a tie touches" is not literal** (PR body; `Walk::alone`, `injective.rs:1026`). Sure, inspection. `tied` covers cuts, spans, meetings and slits, not two whole edges tied end to end, which is `two_way`'s own case. `each_half…` sets `tied: true` (`:31391`), which the lift would not give that face. Behaviour there is as before the PR.

**NOTE 6.** Two more unguarded conditions survive my mutants: "exactly one edge behind a side" (`:23587`) and the all-edges-end-at-`v` test (`:10659`). Demonstrated.

**NOTE 7.** Refusing a shared slit at more than one visit (`:10353`) looks unnecessary: the "whichever way the slit points" argument also covers cutting any one visit. Cutting the first broke no row, but no row or probe of mine poses it. Likely.

**NOTE 8.** Three tracker rows cite `probes/plane-vertex-many-edges/`, which is not on this head. Sure.

**NOTE 9 (from #10014).** `Walk`'s doc opens with the orphaned `Default for Boundary` paragraph (`:1008`). Sure.

## Style

- **Q1, matters most:** `turns_beside` (`:23575`) works out "the edge both faces own" beside `common_edge`/`named` (`:23445`), and `on_no_loop` repeats `named`'s slit test. Two homes for one rule can drift. Likely.
- **Q5:** `Presentation::Sectors` (`:4869`) is documented as a vertex passed more than once. It now also carries a lone edge's two sides and a visit cut by a slit. Sure.
- **Q2:** at `present_plane`'s sectors the prose outweighs the code, and the superset argument is made in several places. Unsure.
- **Q7:** `(usize, bool)` steps run through every closure; a named type would say which bool it is. The `spelled` closure is written twice in the rows. Likely.

## Ratings

- **Idiom and structure: 4.** Reuses `pieces` and `along` and fails closed on uses; loses a point for the second ownership reading.
- **Test quality: 3.** Good controls and per-half turns, but no reflex shared slit and no row for the cut rim's walk.
- **Honesty of docs and comments: 3.** Limits and unrun checks are disclosed; findings 3 to 5 are wrong or overstated.

Style questions exercised: Q1 to Q5, Q7, Q8. Q6 only for the multi-visit refusal.

## Suites, and what I did not check

- **I overran your suite limit.** My nextest filter also picked up slow-set tests. I stopped it at about 6,130 of 6,257. All 42 reds seen at default ε are in `reds.tsv`. I did not count the PR body's test totals.
- At 1e-6 and 1e-12 I ran the PR's main rows only: all green.
- Mutants ran against the plane rows, `record_ties` and two `three_solids` tests, not the whole fast set, so "survives" means those.
- Not posed: two slits at one vertex, a slit ending on a ring (both refuse, by inspection), curved rims beside a slit, dependent crates, demos.
- Fuzz cones carry no edge classes, so turns were tested only by the PR's rows and mutants.
- **Disclosure:** while listing remote refs I saw branch names only, including two review branches for the pinched-vertex work. I opened none and saw nothing from the other reviewer.
