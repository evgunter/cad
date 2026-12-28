# Review of PR 11970 at 28a61885dc

**Verdict: NOT-MERGEABLE-AS-IS**, for two MAJORs that both look small to repair. Away from the band I found no wrong side, body, record or name, and boxes only gained.

## MAJOR

**M1. `Sweep` reads a definite side that no point of the corner is on.** DEMONSTRATED, sure.
- `splitting/neighborhood.rs`, `corner_passes`' `sweep`, through `corner_pass::sides_passed`.
- Pose: a prism 1 high over (0,0) (-20,-4) (-8,-18) (-0.02,-0.1), plane through (0,0,1), normal (0, 3ε, 1). Main: whole below, exact, valid. Head: `Join(DegenerateSection)`, and `Finish(SlitUnplaced)` by the reversed normal. The same at ε 1e-9, 1e-6 and 1.37e-12.
- The entries at (0,0,1) hold a `Between: Above` in a corner of about 67° that lies wholly below.
- Cause: a 0.1 side reads On by its far vertex at any bearing. The table takes it as lying along the plane's line, and the face's reach (about 20) makes its sweep definite.
- Drawn: 5,388 slabs with a short side beside long ones. 2,593 that main refused now answer, all right. 38 that main answers right are refused (33 SliverSector, 3 DegenerateSection, 2 SlitUnplaced). No wrong body there, nor in 27,000 more on the head alone.
- A box of zero width on the pose closes on main as whole below, and on the head as the refusal. At any real width both stay open.
- So the body's "No split's answer moves but where the body says so" is false.
- Red row: `topo/tests/a_short_side_whose_far_corner_is_on_the_plane_is_no_line_of_it.rs`.

**M2. Two committed rows go red at ε 1e-6.** DEMONSTRATED, sure.
- `sweep::all a_plane_through_a_cones_apex::a_plane_through_a_{30,45}_degree_cones_apex_cuts_its_closed_forms`. Main is green at 1e-6; the head is red, and red merged with today's main. Both are green at 1e-9 and 1.37e-12.
- They are in the slow set. The body says that set has not run, but not that it is red.
- Pose: the seam ruling held, turned 1e-3. `Reduce(ConsecutiveOnSectors)` became `Join(UnpairedCrossings { crossings: 1 })`.
- The apex now reads right (all Below), so the lone crossing comes from elsewhere on the wall. I did not trace it. The mirrored pose, at azimuth π, now answers whole.
- Stale with it: `splitdoor/a-plane-a-milliradian-off-a-cones-seam-through-its-apex-refuses-consecutive-ons-at-1e-6`, title and text.

## MINOR

**m1. `forms::parting` misreads two walls of nearly equal bends.** DEMONSTRATED on the real function, sure.
- Two rods of one radius with axes a small turn apart always cross. Out of 300 draws each it said:

| radius | turn | apart at the arm | Clear | Touch | Cross | refused |
|---|---|---|---|---|---|---|
| 10 | 1e-8 | 5e-8 m | 14 | 3 | 265 | 18 |
| 100 | 3e-9 | 1.5e-7 m | 125 | 1 | 172 | 2 |
| 1000 | 1e-8 | 5e-6 m | 8 | 1 | 291 | 0 |
| 1000 | 3e-9 | 1.5e-6 m | 117 | 3 | 179 | 1 |

- `product` (forms.rs:108) cancels at the square of the bends, and `product / farther` (:157) magnifies what is left. In my port, the plain difference `2·mean − farther` had the right sign in all of these.
- Not reachable today: the one caller passes `FaceBend::Plane`. The pierce and two vertices are to call it next.
- Red row: `link::forms_rows::review_two_rods_of_one_radius_a_small_turn_apart_cross`.

**m2. Mutants that survive.** Eleven of mine, each alone, on 92 unit rows and 10 integration rows. Red: 1, 4, 5, 6, 10, 11. Green:
- 2: a horn passes a side. The row that claims it uses edges `[Above, Below]`, where the extra side is stripped anyway. sure
- 3: `left_between` keeps a last side like the next edge's. The oracle row calls `left_between` for its expected value too (corner_pass.rs:188), so it cannot see it. sure
- 7: an in-band ray counts as outside (`vertex_section`). No row. sure
- 8: `line_pairs` pairs nothing on a face along the plane. The body discloses this one.
- 9: rule (a) is not handed the extremal rulings. The pit's row stays green, since the knife edge is then found at the rim and the row does not check the site. sure

**m3. `star::germ_line`'s argument is no longer true, and was left** (star/cut.rs:151-165). BY-INSPECTION, sure of the text, unsure of an effect. It rests on every sector being under half a turn, and on a cut sector having an edge definitely off the plane at `span`. An undivided corner breaks both. Where all its edges are short and On, the line would be levered at their length, and could refuse as `NoLine`. I found no pose.

**m4. The body says that it closes `splitdoor/a-face-hinged-on-...`**, but the row is still `status: open` at the head. sure

## NOTE

- **n1.** `vertex_section.rs:588` says that an in-band ray may count as inside because the sine then refuses. `Along` is read at the corner's arm and the sine at the face's reach, so a face ten or more times longer than the corner can read its sine definite and not refuse. It then errs to the stricter side. BY-INSPECTION, likely.
- **n2.** Seeds 95 and 114 part from their members with nothing open, on `PlacementRead::ChartPlacement` signs, 114 at zero width too. A few others refuse `ResultNotAtRest` over a box where each member builds. Main does the same on all. I did not find the exact pose filed.

## Claims

1. **Holds away from the band.** Circle points, each in the face by the solid's membership: about 25,000 corners on planes, cylinders and cones, convex, straight, reflex and at an apex. The differences I ran down were the oracle's own (solids that touch there). Not exercised: spline faces, two corners of one face at a vertex, and true slit tips. False in the band (M1).
2. **Holds on what I drew, false on M1 and M2.** 6,567 splits alike, re-splits included: 5,820 at 1e-9, 533 at 1e-6, 214 at 1.37e-12. Prisms, turned bodies, lofts, Booleans, touching boxes. No wrong volume against membership, except lofts, which had only main to compare with. Names compared on 452 as `SplitNaming`, all alike; the editor's names were not.
3. **Holds**: 2,160 apex poses. None lost, 50 more answer, volumes add up.
4. **False**: M1.
5. **No pose found**, in over 32,000 near-level splits at `f64`. The argument reads sound to me, not proven. Over a box: only the general draws.
6. **The derivation holds** for the two extremes, the lines and the F102 bound, by reading and an `f64` port, not 50 digits. The arithmetic does not (m1). Not run: a reversed gradient, and bends over 1e-6 to 1e6.
7. **Holds**: 327 poses at seven widths, whole records at four members. Many go from open to closed; none goes from closed to open or to parting. I did not re-run the body's conic pose.
8. **No Boolean reached it.** 243 operations of a ring and a plate tangent to it refuse alike on both, all typed.
9. See m2.
10. **Compiles on today's main**: topo, sweep and editor-core with their tests. The unit rows are green there at all three ε, the integration rows all but M2's.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. The first three matter most.
- **Q4/Q7, `EdgeSide::along` means two things** (plane_side.rs). It is set where an edge's far end is in the band, and read as "its tangent lies along the plane's line". M1 is the gap between them, and nothing in the type or its doc says so. sure
- **Q1, two `sweep`s and two `stand`s** (neighborhood.rs:406, vertex_section.rs:534). One question of one corner, levered at the face's reach in one and at the corner's arm in the other, under different names. Neither says why they differ, and they can answer differently. sure
- **Q7, `forms::parting` is built ahead of its use.** Two dead fields under `expect(dead_code)`, and a second face that is always a plane. The unused half is the half that m1 breaks. likely
- **Q4, text that still describes the divided star**: splitting/mod.rs step 4 ("refined against the plane"), `NullEdgeRecord::dangling` ("subdivision entries"), `SliverSector` ("the bisector side"), `ApexSection` and insert.rs:267 ("sub-sector"), vertex_section.rs `VertexRefusal::Star` ("its refinement"), rules.rs' "cap-bisector". The class is prose about dividers under `splitting/`. sure
- **Q1, a name clash**: `forms::parting` calls `geom_brep::parting`, another thing, in its own body. sure
- **Q7, `rulings` goes to rule (a) beside the star** as a parallel array joined by index. It belongs to the sector. likely
- **Q7, `line_pairs` drops the reason** that a face has no reach (`map_err(|_| ...)`). likely
- **Q5, apex rulings are read through `BoundSupport::Bisector`**, though the module says no direction is drawn there. unsure
- **Q2, module docs argue at length** in rules.rs and vertex_section.rs. Mostly old, and this PR adds to both. unsure

## Scores

- Idiom and structure: **4**. One reader and one table replace the dividers; `along` and the two sweeps hold it back.
- Test quality: **3**. Strong oracles for the table and for `parting`, but one is circular and four undisclosed mutants survive.
- Honesty of the docs and the body: **4**. Limits are disclosed well, but "no split's answer moves" and "closes" are not right.

## Ran, and only read

**Ran**: my own crate against main (658a3f1cde) and the head; topo's rows for the split, section, star, forms and corner_pass (fuzz rows skipped); five integration files, on the merge with main at 71bb90b4ad. topo's test binary was built there with my mutants behind a switch, off by default.
**Not run**: whole suites, the slow sets, clippy, the gates, timings, `split_tangent_edge_curved`.
**Only read**: the design decision, DESIGN and ERROR-DESIGN in part, the README and audit diffs, `ends_by`.
