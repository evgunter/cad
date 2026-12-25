Review of PR 11106 at 72577d7ddc against da1eed6f35

**APPROVE-WITH-FIXES.** I found no new silent wrong answer. The one that stays is the known one: a union over a seat with an arc still builds the crack and says nothing, for all three arc tools, the same on both trees. `slab - bars` for "near ends round" also still builds with two faces left on the seat's plane.

The mutants have not run: their test build is in progress. Their results will follow in a short addendum. The verdict does not wait on them, except finding 5.

Probes are on `scalar/review-a-rest-whose-area` (e4d7bf7ee0), `crates/sweep/examples/review_rest_{probe,ops,sunk,box,cells}.rs`. Run them with `cargo run -p sweep --release --example <name>`, on either tree. "Base" is the merge base.

## Findings

**1. MAJOR (loud), DEMONSTRATED, sure. On a round seat, the findings no longer say what to record.**
`review_rest_sunk`, case "clear": a round post standing on a flat tread, touching nothing else.

| Recorded | Base | Head |
|---|---|---|
| nothing | 5 `MayOverlap`, 3 `VertexOnFace` | 4 `MayOverlap`, 1 `ConformalPatch` |
| every touch the census names | **clean** | **4 `MayOverlap`, nothing left to record** |
| the pair and the three joints | 1, `NonPlanarTrim` | clean |

- On the head the seat answers for its joints, so the census no longer names them. Yet a joint's record is still the only thing that clears a round wall (`planar_face_bridged`, census.rs, in `backstop_face_proximity`).
- The PR body says that the round boss needs its joints too. It does not say that the census has stopped naming them.
- Limit: I found no production path that records findings in a loop on such a body. `record_at_rest` is stopped by the `MayOverlap`s on both trees. The loss is to a caller who declares by hand from the findings.
- A fix, or a filed row plus a sentence in the body, would both do.

**2. MINOR (loud), DEMONSTRATED, sure. A decided overlap beside a round seat is now only undecided.**
Same probe, "sunk 0.2" and "sunk 0.01": a round post let into a step's riser, its three joints recorded.
- Base: `TouchInterference`, whose words are "two instances overlap... move the instances", with 3 `MayOverlap`.
- Head: 4 `MayOverlap` and the unrecorded pair. With the pair recorded as well: 4 `MayOverlap`.
- With nothing recorded, the sunk post and one that is only tangent to the riser give the same finding kinds and counts on the head (7 and 1). On the base an extra `EdgeFaceOverlap` told them apart.
- Every sunk pose I tried still refuses on the head. Where a corner is inside ("turned") or the post is square, `InstanceInterference` is still found.
- This answers the brief's question on arc seats. It goes with finding 1.

**3. MINOR, BY-INSPECTION, likely. An unread pair can get a finding that names no pair.**
`report_unread_rests` (census.rs:10087) goes through `chart_region_finding`. For a refusal with a margin that returns `CensusEscalated { cause }`, which holds no face. So claim 1's "a finding naming it" fails there, and `names_faces` cannot match it. It is still loud.

**4. MINOR, BY-INSPECTION, sure. Three texts now say what is no longer so.**
- `work/charttail/a-planar-face-with-a-conic-trim-has-no-region-door.md`: "No recorded seat on a cylinder cap verifies". It does now (the round boss, by both). Its second point, on `pair_region_verified`, stands.
- `confirm_patch`'s doc, census.rs about 17912: a pair with non-planar trims is "refused, never sampled". The witness is a sampled point.
- `an-op-does-not-see-an-operands-unread-contact.md` says that `Bar::Tier3` says something was not read. See finding 6: the bar can also be `Tier3Prime`.

**5. MINOR, BY-INSPECTION, unsure until the mutants run. `report_unread_rests` may have no row that needs it.**
The one row on an unread area (`a_recorded_pair_that_stays_unread_is_not_called_stale`) records the pair, which `confirm_patch` refuses. For arc faces arm 1 names the pair anyway. The case that only this function reports has straight sides past 128 segments and laps inside the band. `review_rest_probe` shape `n` at -5e-9 reaches it: the head adds exactly one `CensusUnsupported/WitnessSegmentCapExceeded` to the base's findings. I would keep a row of that shape.

**6. NOTE, DEMONSTRATED, sure, the same on both trees. For the second PR's row.**
`review_rest_ops`, "assembly of round boss, less a slot across the seat": the operand is `Tier3` with 5 findings. The result is `Bar::Tier3Prime` with no face pair and 2 rows, and `validate_pseudomanifold` on its own records refuses it with 7 findings (base: 11). `Bar`'s doc allows this ("over its records"), but it means that a guard cannot use the bar to learn that a contact was not read.

**7. NOTE, DEMONSTRATED, sure. A real shared area far thicker than the band can go uncertified.**
Shape `j`: a crescent 1e-6 deep at eps 1e-9 is not certified, and is certified at eps 1.37e-12. At 1e-5 deep it is certified at both. It stays loud, with the same findings as the base, but no message says what to change.

## Claims

1. **No silent finish: held in what I ran, except the naming in finding 3.** 35 cases at eps 1e-9, 1e-6 and 1.37e-12, and after a rigid motion. Also 400 random posts on a step, each with and without a round hole in the tread, the overlap counted by cells: 166 overlap, 0 finish without a finding. Not tried: an island in a hole. Two faces of one solid are skipped by the arm (`sa == sb`), as on the base.
2. **A witness is a proof: held.** `InsideBoth` is the one certificate, and both users call it. Pairs that share only a line, a tangent point or a joint (`l`, `o`, `o2`) got no pair. Over a box (`review_rest_box`, half widths 1e-11 to 1e-2) each pair reported is one that the point run reports.
3. **The steps pick nothing: held as to correctness.** Which step certifies changes no answer, but some areas are missed (finding 7). Crossed combs, a 160-sided gear and lapped rounds are all certified.
4. **Mint and confirm agree: held for what I ran.** Every reported pair confirms in both orders, at each eps and after a motion. An unread recorded pair keeps the region door's words. **STEP round trip not run.**
5. **The boss test: held. I do not think it waits for Ev.**
   - On the base, the square boss by its four corners alone is already refused, naming the pair, and passes by the pair alone. The head answers the same, so the round boss now follows the rule that the square one had.
   - Two entries in the body's table can be filled in for the base: the pair alone leaves 8 findings; the pair with the joints leaves 1 (`CensusUnsupported` on the pair).
   - The sentence it rests on: "a meeting with no record is never blessed" (`docs/DESIGN.md`, as the body quotes it). C1 is about how a curved face's side is read, and that is unchanged.
   - Ev's full words on point 2 go on: "but it sounds like the cone may be tighter and hence something we'd want later; if so, adding it as a row would be good". The body quotes only the first clause. The rest does not bear on this, but quote it whole.
   - The body states the other reading openly. Keep that paragraph.
6. **What operations mint: held for straight seats, not for arcs.** The assembly of the square boss holds the face pair. It confirms after a far cut, after a slot across the seat (2 pairs) and after a motion. A union of a plate and a boss that only touch fuses them into one solid, so nothing is left to record. The round boss's assembly records nothing, on both trees, as the body says.
7. **The crack: held.** The rows for 64, 67 and 84 sides pass at rest, united and cut. The arc tools still crack, as you said.
8. **What is left is filed: held.** Arc union: wrong and silent, the filed row. It should also carry finding 6.
9. **Who refuses that did not: nobody, in what I ran.** Flanges with bolt holes, a gear on a shoulder, fluted columns, rounded blocks and the 400 random posts: no body that finished clean on the base refuses on the head. Arc seats refused before and still do. Text on a face not run.
10. **Time: not settled.** I did not time the largest assembly of the fast sets. In the probe, single runs in release (base → head, ms): lapping 200-sided bars 6086 → 1059; many-sided with one shared line 1825 → 2785; crossed combs 938 → 1332; fluted columns 3138 → 2793. The same shapes vary by tens of percent between runs, so I would read only the first as a real change.

On your two reds: I ran nothing on the fillet. By reading, the carry confirms its record through `confirm_patch`, so a proved seat is rightly carried. A record claims a positive shared area, and the witness proves one, so restating that row is right.

## Style

Exercised: Q2 to Q7. Not Q1 in depth, nor Q8.

- **Q4, matters most, sure.** Finding 4: three places cite the premise that this PR removes. As a class, text that says an arc-bounded planar pair cannot be confirmed. I searched for "conic trim" and `NonPlanarTrim` only, so there may be others.
- **Q5, matters, likely.** `planar_face_pairs`' doc (census.rs:9192) still ends "Any other pair the doors do not decide is not this arm's ... so it is never silent". That is the reasoning that this P0 disproved. It is now narrower, but `DoorOne::Unread` (9261) still leaves on it with no finding. I did not find a planar pair that reaches it.
- **Q3, likely.** The second half of `a_shelf_edge_crossing_the_rim_in_plane_never_validates_clean` (tier3_tests.rs) accepts any `CensusUndecidable`, on any pair, while its message speaks of the wall against the shelf. It would stay green if a different pair refused. The old row named the cap.
- **Q2, unsure.** `seat_meetings` says why it is limited to curved outlines partly by what a search "may" do over a box. That is the one part of arm 1's change whose need a reader cannot see from the code.
- **Q7.** `rests_over_area` sits beside `opposed_area`, and `confirm_patch` links to it: a reader looking from either side finds it. The F71 paragraph rightly goes. The remaining line "recorded. Not a" and the rewrapped `m5_pr9_boss_union.rs:128` and `s49_census_jurisdiction.rs:14` were left unwrapped.
- **Q6, deviations.** Disclosed, and improvements: the caps marked `cap`, and arm 1 leaving a decided seat alone. Not disclosed: findings 1 and 2.

## Executed

- topo: 15 of 15 rows (the three `decided_meeting_rows`, the shelf rows, the new file). sweep: 28 of 28 (`s49_census_jurisdiction`, `m5_pr9_boss_union`, `census_containment_cause`, `contfp_reads_arcs_on_their_carriers`, the new file). All five of the restated rows are among them.
- The five probes, on both trees.

## Not executed

Mutants (building now), STEP round trip, text on a face, an island in a hole, the fillet carry, the largest fast-set assembly's time, clippy, the gates, and any slow row.

# Addendum to PR 11106's review: the mutants

Run on 867 `topo` tests (names holding census, tier3, chart_region, rest) and 87 `sweep` tests (census, contact, asm, the arc seat, boss and contfp files), at eps 1e-9. That is not the whole fast set, and `editor-core` was not run. Unmutated, all pass.

| Mutant | Result |
|---|---|
| `opposed_area`: every refusal reads as `NoArea` (the P0's own silence for an unread pair) | **survives** |
| `report_unread_rests` does nothing | **survives** |
| its skip of a recorded pair removed | survives |
| `names_faces` always false | survives |
| `rests_over_area`: the swapped order removed | survives |
| `shares_a_point_along`: `carrier_agreement` not asked | survives |
| the witness reading removed | killed, 11 rows |
| `opposed_area`: `Ok(false)` reads as unread | killed, 17 |
| `InsideBoth` asks one face only | killed, 7, none of them on a rest |
| `opposed_area`: `Ok(true)` reads as shared | killed, 1 (`pass_5_reports_a_shallow_run_as_an_overlap`) |
| `seat_meetings` removed | killed, 1 (`a_pair_decided_to_meet_is_asked_no_gap`) |

**Finding 5 goes up to MAJOR, DEMONSTRATED (sure for the tests named above).** The mend has two halves: a rest is recorded by a witness, or it is a finding. No row I ran holds the second half. If the unread pair were dropped again, as on main, all 954 tests would stay green. The code is right today: the probe's shape `n` shows the finding on the head and not on the base.

I have written a row for it and it is compiling now: two line-bounded seats, 206 sides together, lapping by five eps, asserting `CensusUnsupported` on the pair with `WitnessSegmentCapExceeded`. If it passes, and goes red under the first two mutants, I will push it to `scalar/review-a-rest-whose-area` and send one line. Until then treat it as untested.

The other four survivors are MINOR. The two about skipping cover only a doubled finding. `carrier_agreement` is a premise of the witness's proof, so a row where it alone refuses is worth having if one can be built. I did not look for one.

Later, 16:25Z: the row is pushed, `5d2a46cde0` on `scalar/review-a-rest-whose-area`. It passes on the head at 1e-9, 1e-6 and 1.37e-12 and fails under both mutants (`opposed_area` refusing as `NoArea`; `report_unread_rests` doing nothing).
