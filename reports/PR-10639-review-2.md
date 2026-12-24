# Second review of PR 10639 at 4a535d3f308

**Verdict: NOT-MERGEABLE-AS-IS.** The split now lands cuts it used to refuse and returns a half that tier 3′ condemns and that later operations refuse. Two causes, both in `crates/topo/src/splitting/knife_edge.rs`, on ordinary bodies (a thin bored plate, a washer, a countersink). A trial fix of each turned its row green and turned none of the 70 sweep rows I ran red, at three ε. The rest of the change held up well.

Base = merge base 60511be65d. My rows: branch `lever/split-face-review-2` (09fe464ceb), three files, all red at this head at 1e-9. The mutant switches and the grid harness are not pushed. I would keep all three; the washers' matters most. The rows ran in a tree with the switches compiled in and off; the pushed branch itself was not built.

## Findings

### MAJOR 1. A lean *along* a short bore is read over the run *across* it, and the cut lands
`knife_edge.rs`, `Cut::parts_from_above` and `Cut::corner_on`, through `Cut::dihedral`. DEMONSTRATED.

`classify_dihedral` reads the whole angle between the plane and the wall. `dihedral` hands it that angle with the run across the wall (up to the radius), so a plane that leans only along the ruling has its lean multiplied by the radius, not by the ruling's length. Past 10ε over the radius it reads "corner", above and below, and the in-band or zero reading of `LEAN_ALONG` is dropped (`(Dihedral::Corner(_), _) => Some`). The module doc says the two leans "are read apart" and gives the reason for a long narrow bore. This is the opposite shape, a short wide one.

- Washer: bore r, outer 3r, length l. Cut through (r,0,0) by the plane tangent there, leant along y by c·ε/r. The lean over the ruling is c·l/r in ε.
- ε = 1e-9, c = 12, 20, 50, 90: (r,l) = (1, 0.01), (0.5, 1e-3), (0.1, 1e-3), (0.01, 1e-4) all land. So does (1, 0.03) at c = 12 and 20, and (0.5, 1e-3) at c = 200. Over the ruling that is 0.02ε to 0.90ε.
- Tier 3 passes both halves. Tier 3′ on the half that keeps the ruling: `FaceThroughEdgeWedge { edge, face, witness: (1.0, 0.005, 0.0) }`. The bore's edge lies within ε of the section face over its whole length.
- **The half cannot be used** (r 1, l 0.01, c 50). Its union with a block 50 units away refuses `EdgeInFace { gap: Tangent }`. Cut again at mid-height it refuses `UnplacedHole`. Its union with a block across its rim is `Escalated`. The other half does all three.
- Same at ε = 1e-12. At 1e-6 all but three of these cuts land too, and tier 3′ calls them `FaceThroughEdgeWedgeUndecided` (in band), not condemned.
- Cones too: r 1, l 0.01, taper ±0.5 and 2, and r 0.5, l 1e-3, taper 1, at 0.13ε to 0.56ε over the ruling (0.03ε to 0.25ε for the last).
- The base refused every one of these cuts (`ClearOnItsNeighboursSide`).
- The verdict is not monotone in the lean. For r 1, l 0.01: c 0 to 0.6 `KnifeEdge`, 5 in band, 12 to 90 **lands**, 200 in band.
- In my grid, 24 of the cuts that newly land at 1e-9 are of this class (a 4×4×1e-3 plate with a bore of 0.5). The newly landing cuts of the other five bodies I read at tier 3′ (crown, cone sector, small fillets, pit, shaft; vertices 0 and 1) are clean.
- Mechanism: taking the ruling's component out of the plane's normal before `parts_from_above`'s dihedral makes the washers refuse at all three ε.
- Row: `a_washers_short_bore`. Red at 1e-9 and 1e-12, green at 1e-6, since it asserts only the condemned finding.

### MAJOR 2. `leans_along` takes the lean from a different ruling
`knife_edge.rs` `Cut::leans_along`, `Reach::known_run_along`. DEMONSTRATED.

`known_run_along` projects *every* known point of the face onto the ruling's direction. "The lean is one number all along the ruling, so a point on either side of the plane shows it" holds for points on that ruling. A wall whose far side is longer passes "no knife edge" on a point that is nowhere near the edge.

- Tube, bore 0.1, outer 0.102, end cut at slope 2: the ruling at the vertex is 0.01 long, the opposite one 0.41. Tangent plane leant 12ε and 20ε over the long side (0.29ε and 0.49ε over the short one), both normals: lands. Tier 3 passes, tier 3′ gives `FaceThroughEdgeWedge` with witness (0.1, 0.005, 0) on the bore's half. The base refused.
- Red at 1e-9 and 1e-6. At 1e-12 the join refuses, so the row stands down there.
- Mechanism: counting only known points on the ruling makes this row green and leaves MAJOR 1 red. The trial fix of MAJOR 1 leaves this one red. They are two faults.
- Row: `a_lean_shown_by_the_opposite_ruling_leaves_no_wall_on_the_plane`.

### MINOR 3. `KnifeEdgeUnread` is reached, and what it says is untrue there
`knife_edge.rs` `Cut::corner_on` (`(None, _) => KnifeEdgeUnread`). DEMONSTRATED.

Cove r 1, 1e-3 rad wide, with a block united onto the bar's end so that a vertex stands on the rim 5e-7 rad from the wall's end. Plane turned +1e-3 rad about the ruling, ε 1e-9, both normals. It refuses "for want of a point known on the face there". The wall's end is a known point there, 0.5ε off the plane. `corner_from_below` returns `None` when known points are all read on the plane or on the other side, not only when there are none. The base refused `ConsecutiveOn`, so no verdict is lost. The body says no cut reaches this refusal, and keeps the mutant "a wedge with no known point passes" partly on that ground.
Row: `a_wall_ending_in_band_past_the_vertex_is_known_there`.

### MINOR 4. `SectionError::KnifeEdge` still does not refuse as unbuilt
`splitting/section.rs`. BY-INSPECTION. `plane_section` says "the section plane is tangent to a curved face from inside the material … Recourse: move the section plane". The split's own text says a split cannot build one yet. The PR does not touch this door, but claim 9 says "everywhere it reaches a user".

### MINOR 5. Rows that pass without asserting
BY-INSPECTION, against `implementer-discipline.md` §8 (no silent skips, `test_utils::vacuity::stood_down`).
- `a_plane_off_a_long_bores_far_end_leaves_no_edge.rs:24, 65, 121`: bare `return` by ε.
- `split_tangent_edge_curved.rs:1050`: bare `continue` in `a_plane_leaning_off_a_bores_wall_leaves_no_edge_on_it`.
- `a_cut_along_a_narrow_cove_is_a_knife_edge.rs:60`: the `bowed` filter empties the loop at 1e-6.

### NOTES
- 6. `corner_from_below`'s doc says a known point "shows the part to run at least as far as itself". A wall that ends or notches before that point refutes it. No wrong cut found from it. BY-INSPECTION.
- 7. A lean just under ε along and one just under ε across are decided apart, so a plane nearly 2ε off a corner of the wall can be called tangent. It refuses, so nothing unsound. BY-INSPECTION.
- 8. The open row `work/tang/second-order-side-readings-…` still has the removed functions in its title.
- 9. The PR is a draft, and hosted CI at the head skipped every test and lint job (`gate ok` only). The evidence is the body's local runs, as the body says.

## Claims

| # | result |
|---|---|
| 1 acts only on claims | Not broken for faces beside the edge. The knife-edge exits act on a claim about another ruling (MAJOR 2) |
| 2 knife edge = what tier 3 would read | **Broken**, MAJOR 1 and 2. Tier 3 proper passes the halves; tier 3′ and the next operation do not |
| 3 only cylinder or cone, material outside | Held. By reading: sphere, torus and spline sectors refuse earlier, at the carrier gate |
| 4 only the wedge's side from below | **A body that tells it apart exists**: the cove of MINOR 3. With points on either side counted its refusal changes from `KnifeEdgeUnread` to `ConsecutiveOn`. Both refuse, so I found no wrong landing from it, and no row holds the filter by verdict |
| 5 between tangency and corner refuses in band | **Broken**, MAJOR 1: tangency, in band, *lands*, in band. No wrong side taken otherwise: 25,274 / 24,512 / 25,274 cuts at 1e-9 / 1e-6 / 1e-12, both normals; no volume moved against the base, sums right, no landed half fails tier 3. My volume oracle gave no number on 2 cuts at 1e-9 and 56 at 1e-12, the same count on the base |
| 6 no-corner edge only on `AllOnSideOrZero` | Held by reading and grid. The mixed case's `Below` is documented in `rules.rs` as a free convention; `[topo.split-face]` does not mention it and nothing is filed |
| 7 apex along every ruling | Held: "apex never asked" and "reach not used at the apex" both go red. No new apex body built |
| 8 only the narrow cove is lost | Held. Landed → refused: 15 / 0 / 12 cuts, all on one cove 0.01 rad wide |
| 9 refusals are true, unbuilt everywhere | **Broken** in two places, MINOR 3 and 4 |
| 10 removed surface unused | Held by grep, note 8 aside |
| 11 no `f64` rounding bound; `Interval` encloses | Held as far as run: 1,471 `Interval` cuts at 1e-9, answers identical to the base's. No bound found by reading |
| 12 changed rows are right | Held, with MINOR 5 and the weak row under Style |
| 13 rows go red under my faults | See below |
| 14 statements about runs | Held as statements. My grid agrees that nothing is lost outside the coves. The 16,128-test run was not repeated |
| 15a square cut at `Interval` | Held, by the 1,471 cuts |
| 15b lean along and across split | **Broken** for short walls, cylinder and cone (MAJOR 1), and for unequal rulings (MAJOR 2). Slanted cones not tried |
| 15c cove cost stated, pinned, as narrow as said | Held, by the grid at three ε |
| 15d what the body says it ran | "No finding calls a half unsound" is about its own grids. They did not show the short wide bore, so it reads wider than it is |
| 15e arguments for survivors | "No body reaches it" is false for `KnifeEdgeUnread` (MINOR 3). The others I did not refute |
| 15f `KnifeEdgeUnread` unreached | **Broken**, MINOR 3 |
| 15g `VERTEX_SECTION_SINE` | I agree with the author: it licenses a division and sends no face to a side. It would be better filed than left in a PR body |

**Mutants (claim 13).** I planted 21 single faults and ran the 70 sweep rows of the PR's changed and nearby split files, and topo's `rules`, `parallel_face` and `neighborhood` unit rows, at 1e-9. That is a subset of the body's 1,301 rows, so a survivor here may have a catcher elsewhere.
- Caught (13): lean read signed; thin side turned over; cones never asked; apex never asked; `EdgeEndsAcross` dropped leaving above, and below; `FaceAcrossItsEdge` dropped; mixed neighbours sent above; the site always the vertex; an in-band `on_side` told as unproved; an unproved side taken; the apex candidate past the crossing; the apex read at 1 and not at the reach.
- Live and argued in the body (3): in-band lean along dropped (close to its "not read from above"), the same-side exit skipped, every boundary piece counted.
- **Live and not in the body (4):** the run measured from the vertex and not from the edge's line; points read *on* the plane counted as the wedge's; `FaceAcrossItsEdge` read only on the entry's own sector's bounds; **a face whose side is in band taken as on that side** (`rules.rs`, `OffSide::InBand`). The first, third and fourth also changed nothing over 2,568 cuts of seven bodies. The fourth is the one to hold with a row: of its two siblings, unproved has one and across was not planted here.
- The 21st, "either side's points count", is in claim 4. I ran it on the cove poses only.

## Deviations from the specification
- Reported by the body: `VERTEX_SECTION_SINE`, the mixed case, the narrow cove, `EdgeEndsAcross`.
- Not reported: `[topo.split-face]` says "Where the plane does not lean across the face, it is a tangency". The plane of MAJOR 1 leans only along the ruling, so the clause calls it a tangency and the code calls it a corner. A long bore leant along by more than the band over its length lands too. That one looks right, since no ruling is left, but it is not what the sentence says; the clause's wording and the module doc's two levers should be made to agree.

## Scope and ergonomics
- `EdgeEndsAcross` is common: 1,710 of 25,274 cuts at 1e-9 at the time I counted them, mostly former join failures on bored plates cut 1e-6 to 1e-5 rad off the wall. No landing was lost to it, and it names the edge, which is better than the join's error. It is ranked P3; a user turning a cut plane near a bore will meet it often.
- The other new landings (140 cuts at 1e-9) were refused `split_sector_coplanar` on the base, and the ones I read at tier 3′ are clean.
- `split` gates at tier 3 only. That is filed already (`work/heldrecords/…`), but it is why these two faults return a body rather than an error.

## Rubric
- Idiom and structure **4**: one module, one question, readings named on their own rows; the lean split is right in `leans_along`'s lever and lost inside `dihedral`.
- Test quality **3**: strong rows for slanted, long and apex walls at three ε; no short wide bore past 0.6ε, one assertion that any refusal satisfies, silent ε skips.
- Doc and comment honesty **4**: unusually frank about survivors and cost; the "read apart" and "one number all along the ruling" sentences are false as coded.

## Style
Questions exercised: Q1 to Q8. The first two matter most.

1. **Q5, `knife_edge.rs` module doc, "A lean along the ruling and one across it are read apart" — sure.** The sentence states the invariant the module rests on, and `dihedral` breaks it. A reader checking the code against the doc stops at `LEAN_ALONG` and is satisfied. The class is a doc that argues one direction (long and narrow) of a two-sided property. `leans_along`'s "a point on either side of the plane shows it" (`knife_edge.rs:243`) is the same: true for the ruling, applied to the face.
2. **Q3, `split_tangent_edge_curved.rs:974`, `a_plane_tangent_to_a_rounded_end_tilted_off_its_flat_goes_by_the_flat` — sure.** The tilted-in half asserts only that the body is not returned whole. Any refusal, and any pair of halves, passes. The name claims the reading decides; the row does not check that it did.
3. **Q3, the silent ε returns of MINOR 5 — sure.** Five sites in three files. The class is a row that goes green at an ε where it asserts nothing. The run says nothing about it.
4. **Q1, `Reach::known_run_along`, `known_runs_from_line`, `across_and_along` — likely.** Three near-siblings: one projects and takes the farthest, one measures from a line and lists, one reads from above and gives both. Whether a point must lie on the line is not in any of the names, and that is exactly what MAJOR 2 turns on.
5. **Q5, `knife_edge.rs:276`, `corner_on`'s `match (kept, above)` — likely.** `None` means both "nothing known" and "known, but not on this side". The refusal's text picks the first meaning.
6. **Q6, `VERTEX_SECTION_SINE` (`vertex_section.rs`) and the mixed `Below` (`rules.rs:127`) — likely.** Two decisions a later reader needs, one recorded only in the PR body, one only in a module doc. Neither has a tracker row.
