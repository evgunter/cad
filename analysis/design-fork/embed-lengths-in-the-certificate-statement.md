# Design question (EMBED): what the embedding certificate may multiply by a length, now that no run gates it

Read `docs/prompts/designer.md` in full before you start; it binds you. You are asked for a recommendation with its argument, in the two sections that file names, ≤150 lines. Read-only: build nothing, push nothing. The options are yours to find; this statement names none.

## What is ratified

`docs/DESIGN.md`, `[topology.tiers]`, on `origin/main`. Since Ev's ruling on PR 8452 (2026-12-06) the embedding question, beside what two faces share, asks distances of boundary parts to the other face ("the asks"), and the clause says: "A certified pair of cells is proved to meet only on what the cells share: no length gates that proof, and it answers for no part of a boundary." The sentences after it still read: "Where the two leave what they share along one tangent ray (an edge's end, a cusp or a knife slit; at a vertex, two faces' corners sharing a ray, or one face's two edges leaving it along one), the angle is zero and the parting is read one order up: half the run squared times their relative curvature passes by more than the band, the two curvatures decided apart. A cell holding such a contact is read by that reading and never cut down to the walk's floor; where the curvatures are not decided apart it refuses at once as ambiguous, naming the contact, its recourse the relative curvature's reciprocal ([tolerance.epsilon])."

PR 8521 (open, with Ev; branch `origin/embed/ev-part-reading-edges`) edits the same clause: among other things the flat-face formula sentence, which defined "the run" ("how far it reaches from what they share"), goes, and the second-order sentence is given its referents back without deciding anything. Read its diff; nothing in it settles this question.

## What is about to be built, and what its measure-first found

A unit (`work/embed/no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question.md`) removes the first-order lever from the certificate and deletes the runs tier 3 keeps for it. On main that lever is `parts(rates, ψ, extent, band)` with `extent = extent_of(x, y, near)`, the lesser of the two faces' kept runs (`crates/topo/src/injective.rs`). Its lane read every site first and found three kinds of length that remain, which the ruling does not plainly settle:

1. **The second-order reading.** `second_order_edge` → `end_parted` → `curves_off(κ, extent, band)`, and the pencil (the lens node), which calls `curves_off` at `extent_of`. Both read the same kept run; with no extent the read is `EndRead::Never` and the pair refuses. Measured on the body of `a_declared_wedge_0_kiss_holds_by_the_second_order_arm` (a lune of two internally tangent circles, extruded; its extent is exactly 2.0 m): of 76 end reads, 19 read Parted and 57 Undecided. Every Parted read had the relative curvature in [0.11, 0.71] and a sagitta at the run of at least 0.22 m, 2·10⁷ bands; every Undecided read had a curvature enclosure straddling zero. The pencil's reads on the same body: sagitta 0.41 to 0.85 m. On this body the reach decided nothing and the sign of the relative curvature decided everything.
2. **A tie's arm.** `tied_parted` reads `parts(.., tie.arm)`, a sagitta at `tie.arm`, and `level` = a slope difference × `tie.arm`. `tie.arm` is the shorter tied edge's length, bounded from below, kept by tier 3 with the tie. It is not the run; it is a length in a cell's certificate.
3. **The "five more" sites** (`work/embed/five-more-injectivity-margins-are-levered-at-a-cell-of-the-sweep.md`, P1, parked on the unit): `leaves_graph`, `leaves_line` and the walk's rise, the column's advance, the monotone arm, the cusp; and beside them the corner leans (`ray_inside` at an edge's whole length, strip-end leans) and `CORNER_VERTEX`'s gap × speed. Each multiplies a rate or a sign by a width of a cell, of a piece of an edge's span, or of one face's own edge. By the lane's reading each guards something of ONE face's presentation (a chart curve advances, a corner's edge leaves toward its face, a chart is injective over a cell) or tier 3's End class; none is a distance to the other face.

Also measured, on main, with every run-levered `parts` answering true and `curves_off` answering the curvature's sign at the enclosure band (the tie's arm untouched): over 269 rows holding every pinned Departure, SecondOrder and Budget refusal the lane found, **no pinned verdict moves**; receipts move on bodies that are Embedded either way. So no body on main is refused by the lever where that mutant would certify it, and no row goes red when the lever goes. The bodies that must still refuse once it goes (a tongue or sliver within the band of the other face) are refused by the asks alone.

## What needs deciding

- What each of these three kinds of length is evidence of, and whether they are one question.
- What the second-order reading, and the pencil, read once tier 3 keeps no run for the question, and what the sentences of `[topology.tiers]` quoted above should then say (including the recourse they name).
- Whether a tie's arm, and the widths in the "five more" sites, are "a length gating that proof" in the sense of the ruling, and what each should read.

## Where to look

- `crates/topo/src/injective.rs`: `first_order`, `parts`, `curves_off`, `extent_of`, `departing`, `curving`, `second_order_edge`, `end_parted`, `tied_parted`, the pencil, and the sites named in 3. `crates/topo/src/clearance.rs` (the walk; `Bound::pair`).
- `docs/DESIGN.md`: `[topology.tiers]`, `[topology.census]`, `[tolerance.epsilon]`, `[tolerance.recourse]`, `[tolerance.measure]`.
- Rows under `work/embed/`: the unit's, `a-run-behind-a-verdict-is-a-bound-read-at-a-resolution-chosen-ahead-of-the-decision.md`, the five-more row; `work/embed/log.md`, the entries of 2026-12-06.
- Ev's own words on the ruling: `gh api repos/evgunter/cad/issues/8452/comments` (comments by `evgunter` that lead with "(EMBED orchestrator)" are the orchestrator's, not Ev's) and PR 7994's.
- Heads: `origin/main`; `origin/embed/near-run` (the asks, in flight); `origin/embed/wedge-clears` (PR 8359, in review).

Check provenance of any ratified sentence you would change (`git log --all -S'<short phrase>' -- docs/DESIGN.md`; this checkout may be shallow, so say if it cannot be traced).
