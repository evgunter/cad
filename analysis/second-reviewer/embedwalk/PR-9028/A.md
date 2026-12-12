# Review of PR 9028 at frozen head `f374d3f6e5` (`embedwalk/lune-pole`)

## Verdict: APPROVE-WITH-FIXES

I found no counterexample on a body tier 3 accepts. I did find one on a body tier 3 refuses, and it also fails on main's `sheets`. The fixes I would ask for before merge are M1 (one guard, or a stated dependency) and M3 (the pins leave most of the soundness-bearing arms unpinned). The rest are doc fixes.

File:line references are at the frozen head. Confidence words are `sure` / `likely` / `unsure`.

## Claims, as tested

| # | Claim | Result |
|---|---|---|
| 1 | The reader returns slivers only on proof | Holds on valid bodies in everything I ran; two reader-level gaps (M1, M2) |
| 2 | Memo, read order, distance arm parts a pole-only cell | Holds by inspection; `Hull::part` is `None` only when empty, so the `Part` refactor changes nothing for plane parts (sure) |
| 3 | Soundness | See M1, M2 and the fuzz below |
| 4 | Pins green at default/1e-6/1e-12; the three stated mutants red | Green at 1e-6 and 1e-12 on my own runs; default leg taken from the PR's gate. I did not re-run the PR's three mutants. My own mutants: one red, two survive (M3) |
| 5 | Census 370/147 | Green on the frozen head (48928217606, 1/1 passed). I did not count the 20 reads by hand or re-run the slow sets |
| 6 | Witnesses still refuse; row stays open | Not re-measured; the row text matches the PR body |

**Fuzz against the point door.** I ran `sphere_pole_slivers` on 2,500 cells per face, half of them with the extent widened to force the column reading. Cells were seam-crossing, a turn on or back, edge-aligned, and from 1e-9 to 6 rad wide. Every band point outside the returned slivers was then placed by `station_region`.
- Coordinate-line rows (run 48928264898): lune, its complement, a 1e-4-wide lune, a 5.6-rad lune, a seam-crossing lune, two zones, a pole sheet. About 330k band samples, 0 placed `In`.
- Rows that are not coordinate lines (run 48929627043): the lune sheet on a sphere whose polar axis is tilted 1e-3, 0.05, 0.3 and 0.5 rad. About 178k band samples, 0 placed `In`, 0 undecided. With the chart pole inside the lune the extent is `None` and nothing is read.
- The only non-`Out` placements were `OnEdge` / `OnVertex` within the band of an edge or pole; their cells were certified clear of the boundary, by as little as 9.5e-13 rad.
- Fixed cells behaved as claimed: inside the copy a turn on → `None`; edge-aligned `(1.9, 2.2)` and `(1.9+ulp, 2.2)` → `None`; whole-turn cell → `None`.

## MAJOR

None.

## MINOR

**M1. The extent reading is unsound where the face is the far side of a loop that does not wind. DEMONSTRATED, on a body tier 3 refuses.** `crates/topo/src/injective.rs:3868-3870`.
- Fixture: the PR's own `lune()` construction (lune sheet, second face's sense turned), on a sphere tilted so both chart poles lie inside the complement face.
- Run 48930182833: on three such faces, every one of 9,002 / 12,558 / 7,868 band samples was placed `In`, outside the returned slivers, over 232 / 326 / 204 cells read.
- Run 48931190942: for the pole cell `u ∈ (−0.0577, −0.0518)`, `v ∈ [−π/2, −1.4]` the door says `In` at four points, the reader returns one south sliver, and `parted_on_faces` parts it from an inner cell of the same face inside its rectangle (`[−1.45, −1.42]`). The whole-hull control does not part.
- Why it is not a MAJOR: `validate_geometric` refuses that body with `ChartSingularityNotAVertex` (north and south, interior) and `CurvedSenseInverted`. The PR's own fixture reports only two `DescriptionNotAdjacent`. Main's `sheets` reads the same cell `Missed` (same run), so the premise failure predates this PR.
- What is new: the premise now bears on the distance path for a curved face, which until now read the cell whole. `injective.rs:165-169` says the walk is also asked of construction-state bodies.
- The column reading does not need the premise. Asking the station on the extent reading too would close this for one door call; otherwise the reader's doc should name the tier-3 check it rests on.
- Confidence: sure of the demonstration; unsure whether a body tier 3 accepts can reach it (a far-side face whose poles are vertices of a ring is not excluded by anything I found).

**M2. A row past a polar latitude is read as clear. DEMONSTRATED at reader level on a hand-built `Boundary`.** `injective.rs:3882` (`north <= bv.0`), `3893-3897`, `3842`.
- `on_canonical_sheet` is asked of the outer loop's extent only. A ring row lifted through the pole stands at `(u+π, π−v)` on the canonical sheet, which may be in the band.
- Run 48928264898, `review_twin_ring_row`: outer `[0.3, 5.0]`, ring row `u = 1.0`, `v` from 1.2 to 1.94, cell `(4.08, 4.16) × (1.3, π/2)`. The reader returns the north sliver; the same row stated canonically at `u = 1+π` gives `None`. `face_extent` accepts both as `Known`.
- Reachability: unsure, likely not. A ring through a pole touches an outer loop that holds the pole, which should make it one loop. The guard (a box past a polar latitude by more than the slack is not clear) is a few lines.

**M3. The pins leave most of the soundness-bearing arms unpinned. DEMONSTRATED.** `crates/topo/src/clearance.rs:11755-12055`.
- Mutant m1 (run 48928443406): every row that is not a coordinate line reads clear, an unread row reads clear, and every latitude row reads clear. All three pins stay green.
- Mutant m2 (run 48928451000), combined: joint boxes dropped, twin latitudes dropped, the `on_canonical_sheet` gate dropped, the `c.capped` gate dropped, memo key collapsed to `(false, 0, cell)`. All three pins stay green. Because they were combined, I am sure only that the combination is undetected.
- Mutant m3 (run 48928458522): only the stored copy tried, no turn copies. Red on `a_pole_cell_its_face_holds_off_the_pole_is_read_whole`, as it should be.
- Every pinned row is a meridian. The witness's `6v5` is a lune cut by the other ball, so its boundary very likely has rows that are not coordinate lines. The arm that would read them is covered only by a measurement that is not in the diff.
- The tilted lune sheet and the zone / pole sheets I used would pin the chart-box and latitude arms cheaply.

**M4. "No ε is conceded" overstates.** `injective.rs:3817-3819`, PR body. BY-INSPECTION, likely.
- The column reading's last step is the band-decided point door (`contain.rs:1130-1140`, `OnEdge` / `OnVertex` inside the band), not an enclosure.
- The extent reading takes `Boundary::extent`'s met-corner hull, which the module docs list among the ε concessions (`injective.rs:81-90`).
- The reader's own comparisons are strict, as claimed.

**M5. Docs describe only the extent reading, or only planes.** BY-INSPECTION, sure.
- `clearance.rs:5491-5492` and `5547` say a sphere cell "its extent misses"; the column reading reads cells the extent covers, and it is the one that reads the witness.
- `clearance.rs:5700-5705` (`parted_about_loci`) and the module doc at `98-104` still say only plane faces' cells are narrowed.
- `docs/predicate-dimension-audit.md:1270-1273` likewise.
- `injective.rs:150-158` says "On a curved face the distance arm reads it", meaning whole. That now has an exception.

## NOTE

- **N1.** `clearance.rs:5576-5578`: two slivers (a cell reaching both poles) fall to `Part::Whole` silently, while the docs say "the cover over its slivers". Sound. (sure)
- **N2.** The reader's stations land in `RegionMemo::stations`, so `decided()` (`clearance.rs:4054-4061`, receipt text at `3362-3365`: "centre stations a point door placed") now counts them. (sure)
- **N3.** `work/embedwalk/two-readers-decide-a-cell-holds-no-point-of-its-face.md` is open on exactly this class. This PR adds a third reader with a third band rule (none), whose discharges count as `discharged`, not `outside`. Neither the row nor the PR mentions it. (sure)
- **N4.** Closure red on this PR is `pncad … the_north_star_audit_has_a_row_for_every_tour_stop` (run 48924371994). The diff touches nothing near it. `gate ok` is green on the frozen head.
- **N5.** PR comments are from `github-actions` only; nothing foreign.

## Style

Questions exercised: Q1 (prose and constants grep, `sheets`, `ChartCurve::raw`), Q2, Q3 (by mutants), Q4 (grep for citers of the plane-only parts rule), Q5, Q6, Q7. Q8 only in part: I read the whole reader, `cell_hulls`, the memo and the new test module, not all of `injective.rs` or `clearance.rs`.

- **S1 (Q1, likely).** `injective.rs:3900-3909` re-spells `ChartCurve::raw` (`injective.rs:9210-9224`): same `chart_box` call, own certification check, a hand-written `frame.is_none()` filter.
- **S2 (Q1, likely).** `apart` (`injective.rs:3863-3870`) and `sheets` (`4649-4676`) are two readings of "the cell misses every copy of the extent", one with slack and one without. `sheets` also inlines the turn ladder that `turn_ladder` now provides.
- **S3 (Q1, class).** N3 above. I would also look at `cell_region`'s `Outside` and `plane_part_corners`' empty part.
- **S4 (Q2, sure).** The reader's doc is about 65 lines of proof for about 100 lines of code, and the PR body restates it. The proof's weakest step, premise P, is the one M1 breaks.
- **S5 (Q7, unsure).** `Off<'a> = &mut dyn FnMut(bool, (f64, f64)) -> bool` is threaded through three functions so that one leaf can ask one door; the `bool` is a side flag re-decoded at both ends (`clearance.rs:2758-2764`, `5572`).
- **S6 (Q7, likely).** `2.0 * chart_slack` at `injective.rs:3834` is a second, unnamed slack scale beside `chart_slack` and `few_ulps`.
- **S7 (Q6, likely).** "Sphere cells beside a pole … not kept, since its cost was not measured" is recorded on the row but has no scheduled follow-up of its own. The cone / spindle / spline exclusions likewise sit only on this row.
- **S8 (Q3, sure).** In pin (i) the "widened extent" case passes under m1 and m2, so it only shows the column reading returns something, not that any of its checks hold.

## Spec deviations

None against the row's arm (1). The reach gate (pole cells only) is a disclosed narrowing; see S7.

## Rubric

- **Idiom / structure: 3.** One home for the parts rule and a clean `Part` enum, but the reader re-spells two existing readings and threads a `dyn` closure three levels.
- **Test quality: 2.** The three pins can fail and the stated negatives are real, but two broad mutants over the soundness-bearing arms survive, and the arm that reads the real witness has no pin.
- **Doc / comment honesty: 3.** The proof is careful and mostly right; "no ε", "its extent misses" and the unnamed dependence on tier 3 are overstated or stale.

## Runs (hosted `probe.yml`; `topo`, default ε unless said)

| Run | What | Result |
|---|---|---|
| 48928202017 | pins, frozen head, ε 1e-6 | green 3/3 |
| 48928210122 | pins, frozen head, ε 1e-12 | green 3/3 |
| 48928217606 | `geom-core` census, slow | green 1/1 |
| 48928264898 | fuzz on 9 coordinate-line faces, fixed cells, twin ring row | red by design (tests report through panics) |
| 48929627043 | fuzz on tilted lunes (rows not coordinate lines) | red by design; 0 violations |
| 48930182833 | fuzz on tilted complement faces | red by design; 100% violations (M1) |
| 48931190942 | validators, `sheets`, `parted_on_faces` on the M1 fixture | red by design |
| 48928443406 | mutant m1 | green (survives) |
| 48928451000 | mutant m2 | green (survives) |
| 48928458522 | mutant m3 | red on pin (ii) |

Probe tests were additive (test code, one test-only builder copy, one `#[cfg(test)]` shim). All nine scratch branches `embedwalk/review-9028-r2-*` are deleted and the clone is removed with `clean-lanes.sh`.

## Not verified

- The PR's three mutants, its slow-set comparisons, the witness split counts, the main-splits run 48910470919, and the lathe row's numbers.
- That the 20 new census reads are all in `sphere_pole_slivers`.
- Pins at 1e-9; my fuzz at any ε other than default.
- Posed windows (`w.placed`), capped cells, and `Bound::pair` end to end beyond the PR's pin (iii).
- Whether any production builder yields M1's or M2's configuration on a body tier 3 accepts.
- That the point door's `Out` is right in general; I used it as ground truth.
- Nothing was built or run locally.
- I never fetched the default-ε gate log to confirm the pins ran there.
- That the witness's `6v5` rows really are non-coordinate lines (inferred from the row's description of the cut).
- The foreign-comment check covered the PR's conversation comments only, not review comments.
- Two housekeeping notes: the first scratch commit was briefly made under a generic "reviewer" identity and amended to the session default before pushing; and several status polls ran past the tool's foreground limit and were moved to the background by the harness, with the results read on completion.
