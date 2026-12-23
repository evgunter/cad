**Verdict: APPROVE-WITH-FIXES.** No MAJOR. No body that crosses itself or stands in the band read `Embedded` in anything I built, and no valid body that main holds was refused. The fixes are to claims and row docs, and one test gap.
Heads read: 8537 at `8aabd9489b` whole; 8634 at `6e767eccfe`, the delta since `1b22872a13`. Probe branch: `(a probe branch)` (on `6e767eccfe`).

## MAJOR
None.

## MINOR

**M1. No body row pins the lever's removal; two row docs say one does.** DEMONSTRATED. Class: test gap, and doc or claim.
- I restored the length at both first-order arms on `8aabd9489b` behind a switch (`parts` on `read_apart`'s `(At, At)` and on the carrier arm's `signed`, the extent from `first_order`).
- Red: eight restated cell rows (`a_fold_certifies_by_its_side_at_any_opening`, `a_flat_strip_…_is_certified_on_its_side`, `a_crease_under_the_carrier_and_under_the_bisecting_plane_decides_alike`, `an_eared_strip_in_band_reads_its_ears_run`, `a_thin_wedge_on_a_convex_corners_edge_…`, `the_carrier_arm_reads_each_piece_of_a_two_piece_corner`, `pinched_faces_meeting_a_rounding_apart_are_the_asks`, `a_partner_on_one_edge_crossing_…`). Caveat: rows that call `read_apart` below `first_order` see no extent in my mutant, so they go red for that alone.
- Green: every `no_lever` row at both scalars, `the_controls_are_embedded_whole`, and all four control tongue rows (`the_control_tongue_is_embedded` and `…_in_each_pose_that_builds`, f64 and Interval).
- So the tongue is `Embedded` on 8537 with the run gating the certificate again. What moved it is `OpensWithinBand`'s removal alone.
- `tongue_rows/rows.rs`: "Red where a run gates a cell's certificate" is false. `no_lever.rs`: "Red too where a run gates the certificate again and refuses first" is false (the ask is asked before the walk). The PR body's own table ("the length back … no body row") already says so.
- The tracker row asks that a body which newly certifies be named with the reading that refused it and a neighbour that still refuses. No such body is in either PR.
- 8537's body says of `OpensWithinBand` that "with no run in the certificate that step is false". On this evidence the tongue certifies with the run in, so the refusal was wrong on main's own terms. Could not tell further: I did not run the same mutant on main.

**M2. Claim 6 as dispatched is false; the rows themselves are honest.** By reading. Class: doc or claim (the dispatch).
- Most restated rows now pin a certificate on a configuration that is **in the band**, not valid: the flat strip 5e-12 off its plate, the fold at 0.7 and a thousandth of the band, the crease at the same, the eared strip, the strip 0.6 and 0.8 of the band wide, the two-piece corner's piece at `sin 10°` of two bands, the pinched rims 2.4e-16 apart, the face to exactly 180° whose edge lies a rounding off the half-plane's.
- Each says the refusal is the asks'. Only the control tongue is valid by closed form (5 bands over `A`, a needle 6 bands wide).
- Body rows that carry the refusal: the L and the notch (narrow arm), the taper, the wall over a rim, the sliver. The 180° row cites the taper, which is a different contact (an edge along another face's *edge* a rounding off); no body row holds that one. unsure whether it needs its own.

**M3. The quoted ruling is not in `docs/DESIGN.md`.** Class: doc or claim.
- 8537's body, the tracker row and `no_lever.rs`'s module doc quote "a certified pair of cells is proved to meet only on what the cells share: no length gates that proof, and it answers for no part of a boundary" as `[topology.tiers]`. Thirteen comments cite `docs/DESIGN.md` `[topology.tiers]` for "no length gates".
- DESIGN at both heads and at `e0bf0052da` reads "A pair of cells is proved to meet only on what it shares, or shown to cross, or split." The sentence about length is `crates/topo/README.md`:709. Where I looked: `grep` on the three trees; `git log -S` finds nothing, but the checkout is shallow.

## NOTE
- **N1.** A wedge prism whose far edge is in the band is not built at all (`DescriptionUncertified`, `interval_span_forward` at 3e-9), at any of three scales. So "a wedge at any opening" in the band reaches the question only as an arm over a wider plate.
- **N2.** No curved face with no boundary part goes through the verdict door. `sphere_cap_framed` fails tier 3 (`JoinableVertexAtRest`) at every depth from 0.5 to 1e6 bands, so the cap rows read the asks alone and never the walk. Wholeness through the door is pinned on a plane face only.
- **N3.** A horn's far end is checked at `chord·n̂ > K·ε` above the tied end, which the site says leaves it more than (K−1)·ε off the straight side. That is inside the band by up to ε. It only clears a crossing, as the doc says; the prose "past the band" is about the height above `W`, not the gap.
- **N4.** My mis-named branch `embed/no-run-gate-review-` (no suffix, same commit) is on the remote; the delete was refused ("remote end hung up"). Please delete it.

## Claims
1. **Held, by argument.** Stated before reading the module's: a separator is zero on the shared cell; each piece is zero only on its zero side and strictly signed off it (the derivative across that side, one sign over the whole rectangle, so `ψ∘Φ` is monotone from it); a common point has both signs, so it is on both zero sides, so on what is shared. "Side" is decided from the outward-rounded enclosure of the sine over the cell's rectangle. In the carrier arm the other face is the zero set and pieces need not agree in side. No length enters. What the argument concedes is the zero side read within the band's zero, which bounds a wrong side to ε in depth.
2. **Held on what I built; not falsified.** Families, both scalars, as built and turned, default ε:
   - L, notch, taper with the arm's end 0.3, 0.9, 1.5, 3 bands over `P`: refused by part at 0.3 and 0.9, `Embedded` at 1.5 and 3. 48 bodies.
   - Rim off a wall met at a vertex alone, scales 1 and 1e-2, far vertex at −3, −0.5, 0.5, 0.9, 1.5, 3, 1000 bands: `Crosses` at −3, refused by part at −0.5 to 0.9, `Embedded` from 1.5. 56 bodies.
   - Wedge prism, scales 1e-2, 1, 100, at 1.5 to 1000 bands: `Embedded`; in the band, not built (N1).
   - Not built: a spline face that dips into the band away from its boundary. By argument such a cell has no zero side and is read by distance as on main; not probed.
3. **Held for the tongue** (valid, now `Embedded`). See M1 for what its removal rests on.
4. **Answered.** `enclosure_sign_as` decides against `Band::enclosure_sign()` (zero at `f64::MIN_POSITIVE`), so a sine certifies as soon as its enclosure excludes zero: on plane faces a few ulps, about 1e-15. The enclosure is over the cell's rectangle at both scalars, so it is the stored carriers' side, never a point sample. It is not the side of a body known only to ε: the stored planes can cross by a rounding beside the edge, which is inside what is conceded. A face that thin is then the asks'.
5. **Held.** The height is read from its lower end, signed toward the face, at the band; an undecided height returns `Local` and claims nothing; a far end outside the run's parameters is not asked.
6. **Falsified as stated** (M2).
7. **Could not confirm the 2.7 times.** On my in-band bodies the head is not slower than main: turned arms 2.6 to 8.6 s on the head, 3.2 to 6.4 s on main; the rim at 0.5 band 0.1 s on the head, 7.6 s on main. Debug build, other work on the box, so rough. The author's row was not re-timed.
8. **Reproduced.** Horn: none → both rows red; above → height row; zero → both; unsigned → height row; near → the in-reach row. Exactly the author's table. Asks off → every `no_lever` row red at both scalars, with the wholeness, sliver and cap rows. Mine: part ask off alone → `no_lever` and the sliver red; wholeness ask off alone → the two wholeness rows and both cap rows red; a side read at no strict sign → 8 rows red (`a_wall_over_a_pinched_faces_rim_is_not_parted`, `two_pinched_faces_…`, `faces_crossing_a_pinched_faces_sector_…`, `a_second_crossing_beside_the_junction_…`, `a_cell_holding_the_planes_crossing_…`, `a_cone_crossing_a_posed_sphere_face_…`, `a_proved_crossing_outranks_…` twice). Length back: M1.
9. **Mostly true.** README's *Not yet* on the rest is right for these heads. 8537's "tier 3 still keeps its runs" is right (`Tier3Facts::edge_runs` in `rest_facts.rs`). Wrong: M1's two row docs, M3's citation.

**The rest ask, on `embed/no-run-with-rests-scratch` at `295010a98f`:** the arm, rim and wedge families read the same verdict on every body as on `6e767eccfe`. No valid body is refused with the rest wired. I built no edge that leaves the band and comes back: with straight edges over a plane none exists, and I made no curved one.

## Style
Exercised: Q1 (prose and data sweeps over `injective.rs`, `clearance/`), Q3, Q4, Q5, Q6. Not exercised: Q7 beyond the diff, Q8 beyond `first_order` down and the asks' header.
- **★ Q3, sure.** `tongue_rows/rows.rs` (`the_control_tongue_is_embedded` doc), `near_run_bodies/no_lever.rs:36`: a stated red condition that the mutant does not produce (M1). Class: a row's "Red if" written from the argument and not from a run. I would re-read every "Red if a length gates it again" added here against the length-back mutant.
- **★ Q3, likely.** The unit's own rule has no row that fails when it is undone at body level. A certificate claim needs a body that is refused with the length and `Embedded` without it.
- **Q2, likely.** `docs/DESIGN.md` `[topology.tiers]` is cited for one sentence in 13 comments across `injective.rs`, `no_lever.rs`, `tongue_rows/rows.rs`, and the sentence lives on the README (M3). One home, many copies of a wrong pointer.
- **Q4, sure.** `injective.rs` at 8537 alone still says `SELF_INTERSECTION_DEPARTURE` is "levered at a tie's arm ([`parts`])"; 8634 removes `parts`. Fine if they land together, stale if 8537 lands alone.
- **Q4, unsure.** `crates/topo/README.md`:503–511 still reads tier 3's wedge by "the shorter face's run `R`". That is tier 3's check and not the certificate, but a reader of "no length" will trip on it.
- **Q7, unsure.** `Departs::At(Sign, Interval)` still carries the sine's magnitude, and `sign_on`'s `Zero::Point` arm still takes `ra.min(rb)`. After this unit one production site reads a magnitude (`tied_read`), and none reads the minimum.
- **Q7, unsure.** `a_strip_inside_the_band_is_certified_by_its_side_at_a_wide_wedge` asserts `!read(right, 0.8, false)` and `read(right, 0.8, true)`: one body, two verdicts by how the cell is presented. That is true and odd to pin as a pair.
- **Q6, likely.** The 2.7 times is one measurement with a P3 row and no register that takes it again; the row says the cause is untraced.
- **Q5, unsure.** `near_run_bodies/rows.rs`'s header still describes the file as bodies "narrow beside a shared edge"; `no_lever`'s wall over a rim is a vertex-alone body under it.

## Spec deviations
- Reported by the author: the rest ask is not in these heads; tier 3's runs stay for a child unit; cost row filed.
- Not reported: no body named as newly certified with a neighbour that still refuses (the tracker row's third bullet).
- Mine: the cap could not be asked through the door (N2); `OpensWithinBand` was not put back on main for comparison; 8537 alone was asked only the length-back mutant; no curved or spline probe body; ε 1e-6 and 1e-12 not run.

## Rubric
- Idiom and structure: 4. The removal is a clean subtraction; `read_apart` is now seven lines.
- Test quality: 3. Mutants bite as tabled and the asks are well pinned, but the headline has no body row and two "Red if" lines are untrue.
- Doc and comment honesty: 3. The restated rows say plainly that the asks carry the refusal; the citation and the red conditions are wrong.

## Executed, as against read
- Executed: four builds of `topo`'s lib tests (`6e767eccfe`, `e0bf0052da`, `8aabd9489b`, scratch `295010a98f`); the three probe families on head, main and scratch; nine switch mutants on the head and one on 8537; a cap probe (blocked at tier 3).
- Read only: `first_order`, `sign_on`, `departing`, `read_apart`, `lens_leaves`, `lens_parts`, the asks' header and `ask`; both PR bodies, the two tracker rows, `[topology.tiers]`, the README's embedding section. Not read whole: `injective.rs` below `first_order` (I read the arms and the horn, not every helper).
- No hosted run was looked up; the gate's status is the PR bodies' word.
- Wall clock: about 3 h 55 min.
