# Review of PR 11116 at 607a7b11bf, against b958cb7f66

**Verdict: APPROVE-WITH-FIXES.** No wrong body. The geometric rule holds. One regression should be mended before merge (MINOR 1): bodies that main builds now refuse. A one-condition mend worked in my tree. No MAJOR.

Probe, mutants and seeds: `probes/review-one-circle/` on `review/one-circle` (a82762f9f8, never merges).

What the author's draws leave out: tori below as well as above, a plane with a torus, walls that differ by sector away from the upper body, edges that cross the rim inside their span, and real overlaps. My probe draws these, six operations a pose, against volumes by quadrature of the two meridians.

| 8,472 operations answered by both builds | main | head |
|---|---|---|
| right | 1,187 | 1,807 |
| wrong | 0 | 0 |
| built by main, refused by head | | 36 (10 poses) |

## MINOR 1 — a cover whose side is unread now refuses the edge (claims 3, 5). DEMONSTRATED, sure. Fix before merge.

`off_the_rim` (`reduce.rs`) takes an edge whenever it is clear of the rim, even where its cover is `CoverSide::Unread`. `Unread` admits no end off the surface, so `covered_ends` returns the frontier, and the arms that answered on main are never reached.

- `read_cover_side` gives `Unread` as soon as one boundary sample of the parent face is in band. So one corner of the wall, anywhere round the rim, a little past it (about √(2ρε) to √(20ρε): 3e-5 to 1.3e-4 in my draws at ε 1e-9) makes other edges of that face refuse. The refused edges are far from that corner, and some from the rim.
- Example: `one_circle wall 421 1`. A bell over [0.4, 1.1] rad on a rod, whose wall stands 4.2e-5 past the rim over [1.3, 2.7] rad only. Main builds all six operations; the head refuses all six with `CurvedPierceUnsupported`, on the ruling at 0.7 rad that runs DOWN from the rim.
- Seeds: `wall` 421, 476, 813 (cylinder and torus), 20741 (cylinder and sphere); `plate` 54, 134, 168, 390, 399, 485 (plane and torus; unions only there).
- Tried: letting a face with an `Unread` side answer nothing. On the first `wall` and `plate` ranges no operation is lost any more, and right answers go 715 → 733 and 186 → 198. 20741 builds too. The author's 22 rows stay green.
- The body's "no body that main builds is changed or lost" is true of what was counted, not in general. No row covers this.

## MINOR 2 — two coaxial tori claim nothing, and neither the body nor the README says so (claim 1). DEMONSTRATED, sure.

A barrel's shoulder under a bell (an ogee) glues `RimDoor::Junction`. The rule's own argument ("two circles touch once") covers it, but `coaxial_arm` has no torus–torus row. Such unions build with 6 to 10 readings open, or refuse `CurvedPierceEscalated` or `JunctionEndUnread`. The body's "What it leaves out" omits it. The README states the rule for any two surfaces about one axis and "a ring torus", so it owes a *Not yet* and a row. I found no row in `work/`.

## MINOR 3 — the reason given for leaving out the cone is false for a sphere (claims 1, 10). DEMONSTRATED, sure.

The README and the body say the far nappe may meet the other surface again. For a torus, yes. For a sphere on the axis, no: both of the cone's meridian lines are tangent to the sphere's circle by symmetry, once each. With the cone let in, a ball on a cone (804 operations) goes from 41 right to 87, none wrong and none lost. Leaving it out is fine; the reason should say torus, and the sphere wants a row.

## MINOR 4 — no row goes red for the sector half of "either face answers" (claim 10). DEMONSTRATED, sure.

With only the first, or only the last, of an edge's two faces handing its rims to `BoundCurve::rims`, all 22 rows of the file stay green. Yet two row docs say "Red where ... an edge's own wall alone" is asked how it leaves the rim. The unit row calls `leaves_a_rim` with rims built by hand, so it does not test the wiring in `BoolSector::of_star`. The `reduce.rs` half does go red.

## NOTES

1. **A kernel fault for a legal input.** `plate 113`, A∪B: `ClassificationInvariant` "single-on-edge crossing without a flanking record", where main refused `CurvedPierceUnsupported`; the other order refuses `CurvedBooleanUnsupported`. The plate runs 1.6e-5 past the rim, flush with the ring's side, so it looks like the thin-strip family. It is gone with MINOR 1's mend. DEMONSTRATED; the cause is a guess (likely).
2. **Claim 9 stands.** I looked at 11 more `UnpairedLooseEnds` poses, one of them plane and torus. All are flush, with a step of at most 3e-5 past the rim, so a strip thinner than ε. It also happens at exactly equal radii, and with tori, which the row's text does not say. Likely.
3. **"No pose leaves more open than it did" is not general.** `half_ball` with `SEED=77 DSCALE=0.9`, "draw 28" (radius, shift, lift and tilt all within ε): 8 more `EdgePairPose::OneCurve` open per operation (7 → 15 for A−B), same answers. Also `wall 272`: 0 → 1. DEMONSTRATED.
4. **"Every kind of edge ... spline"** has no row, and my probe has no spline edge either. BY-INSPECTION, sure.
5. **`off_the_rim` wants every answering cover to admit an end**, while its doc says that one parent that decides is enough. An `Unread` parent beside one that decides vetoes it. MINOR 1's mend covers this. BY-INSPECTION, likely.

## The claims

1. True for the four pairs, by the meridian argument. Others that can glue a junction: MINOR 2 and 3, cone with torus, spindle, tube on a bend, splines; they read as before, by kinds or by `JunctionEndUnread`.
2. **The brief's pose does not arise at ordinary size.** A ball cut 1e-6 or more off its equator glued no junction in the `wall` and `plate` draws: the routing reads the wedge as transverse. With walls only 1e-5 tall it can (one pose, torus and cylinder, cut 1e-5 to 3e-5 off), and those operations were right. Beyond that, by reading: the two crossings then stand under ε apart.
3. Fails on refusals (MINOR 1), holds on bodies.
4. The only pair that gains a cover is cylinder with torus, both ways; the table already held the rest. Readers: `beside_rim`; `covering_parents` (`off_the_rim`, `locus_meetings`); `edge_covers` (planar arm, curved arm, spline arm, a vertex minted on a lying edge); `sheets_part`. Each asks for a side of the whole carrier, true on the torus's far side too. The claim is sound; its `Unread` value is what bites.
5. Yes: MINOR 1. An edge along the rim, or one that crosses it inside, still falls through as before.
6. I found no way for two faces to disagree legally: such an edge would lie on both sides of one carrier, so on it. Quarter ball over boxes of rod length: closed, nothing open, verdicts equal to three members'. By reading, two faces deciding in turn can only make records differ, which refuses a leaf and never certifies one.
7. Holds in the unit row's log, and I saw no A/B asymmetry of the rule itself; `plate 113` names different refusals in the two orders.
8. By reading only: a pose in band gives `None` and stays open. A split settles it only where the sub-box leaves the band. I did not run such a box.
9. Note 2.
10. Table below.

| mutant | author's 22 rows | topo's junction and rim unit rows |
|---|---|---|
| first face alone, both halves | red (2) | not run |
| first face alone, `reduce.rs` half | red (2) | not run |
| first or last face alone, sector half | **green** | not run |
| first glued rim alone | green | red |
| cone let in | red | not run |
| `alone` always | red (2) | green |
| pose never shown | red (10) | not run |
| cover without `alone` | red | not run |
| superseded log kept | green | red |
| any side admitted | green | red |

## Style (Q1–Q5, Q7 exercised; Q6 through MINOR 2)

The first two matter most.

- **Q1, sure.** `leaves_a_rim` (`sectors.rs`) and `off_the_rim` (`reduce.rs`) hand-write "read all, one that decides is enough, supersede the rest, a disagreement is a fault". That is `geom_core::ladder::climb_agreeing`, which `sectors.rs` already calls. Both needed a clippy exemption and a line in `system-libm-scopes.counts` to avoid it. `off_the_rim` checks no disagreement.
- **Q4, sure.** `tangency_certifies_side`'s doc still says the coaxial cylinder and torus "keeps its typed frontier", and that sphere with cylinder is the covered pair that never reaches the end-root door. `GluedPairs::cover`'s doc still says a junction's cover comes "only on kinds". Both are now untrue where `alone` holds. `the_table_matches_which_carriers_keep_to_one_side` repeats the first.
- **Q1/Q7, sure.** `rim` and `alone` hold the same rim twice, in `GluedJunction` and in `JunctionCert`. Nothing stops `alone: Some` beside `rim: None`, or two different rims. It is a yes or no about `rim`.
- **Q5, sure.** The README says an edge of one "is read against the circle, and not against the other surface", and that this holds of a plane. `off_the_rim` is called only from `curved_face_arm`; against a plane face the planar arm still reads the plane. It left nothing open in most of my plane poses, so the text is what is off.
- **Q2/Q5, sure.** `BoundCurve::rims`: "Empty where `recorded` is". Not on a divider, where `recorded` is empty and `of_star` fills `rims`. `leaves_the_rim`'s "or the bound is no edge" is off for the same reason.
- **Q3, likely.** No row reaches the superseding in `off_the_rim`: with it off, the 22 rows and the unit rows I ran stay green.
- **Q4, likely.** The open row's id and title still say "parting rim", a term this PR retires. Harmless, but a search for the new words misses it.

## Ran, and only read

- **Ran:** the probe on both builds; the earlier corpus in part (468 operations matched: 66 → 78 right by strict match, 0 wrong, 0 lost); its box probe; the author's 22 rows plain and under 13 mutants plus the mend; 458 topo unit rows (filter: junction, rim, leaves, edge_on_carrier) under 4 mutants. ε 1e-9 only, dev builds at opt-level 1.
- **Probe limits:** many poses refuse in both builds, or fail to build as operands, so 1,807 right answers is the real strength of the hunt.
- **Only read:** claims 4, 7 and 8, most of 6, and the `work/` rows. I did not re-check the body's certification table, its fast-set counts, or its 420 notch unions.
- No suites run, and no comment left on GitHub.
