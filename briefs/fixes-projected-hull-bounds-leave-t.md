# Fix pass: PR 10086, limb bounds leave `T`

The review of `7fb19a65dd0` is below the line, whole. Verdict: approve with fixes. It found no false certificate. Every finding is taken, and this says how.

1. **The cones that moved** (finding 1). Measure it yourself first: read the reviewer's pose in both trees, then say in the body and on the unit row what moved, why, and which way. The row's sentence that no part stood on different sides goes. My reading, for you to check: main read `√|f|` where a cone's lever was in band, and a nappe's part now divides by the lever wherever it is certified positive. That is tighter where the lever is not small, and looser where it is, and the looser bound is the honest one, because `√|f|` can be the distance to the other nappe. If that is not the whole reason for a bound 1,250 times looser, say what is.
2. **`limb_sup` is held by one row** (finding 2). The rule: an assertion on `limb_sup` first says that a limb ran, and then holds the number between two ends that zero does not meet. Apply it to every row that reads the field, the four the review names among them. Each site that records into it (the stated envelope, the shared row's, plane × NURBS, NURBS × NURBS, the on-pair incidence) then has a row that goes red when its recording is dropped. Run those five mutants and say so.
3. **The one production reader** (finding 3): a row in `cell_region` that goes red when `EdgeErrors::of` drops `limb_sup`. It needs an edge whose limb's bound is the greater of the two numbers.
4. **Tracker rows** (finding 4). `certificate-bound-fields…` is mine to close at the merge. For `limb-2s-band-decided-sheet-reading…`, check its "Done when" against the head. If it is met, close it in this PR with the reason, and otherwise say on it what is left. In the other four, correct the names that no longer exist, in place.
5. **`round_bound`'s refusals** (finding 5). Say whether each can be reached from a sound pose. A reachable one gets a row. One that cannot be reached is `unreachable!` with its reason, or goes, by the failure taxonomy (`docs/DESIGN.md` `[failure.taxonomy]`). A miss that has no bound must never read as 0.
6. **Finding 6** is main's and filed. Nothing to do.
7. **"Must not undercut a nappe's own reading"** (finding 7): one row, red when the lesser of the two is taken on a nappe.
8. **The near-band answers of the loop's tube** (claim 6): one sentence in the body on what differs and why it is harmless.
9. **Style.** `limb_sup`'s doc draws its line between bounds and measurements, and limb 1's number is a measurement. Say what the split is: a limb's numbers, at `f64`, against what the schedule decided at `T`. `over_at` on a sheet: a type that cannot hold a sheet if that stays local, and otherwise leave the `unreachable!`, whose reason is stated. Merge the twin rows that now run one scalar. `onpair_plane_nurbs.rs`'s text on its recorded residual follows the field.
10. **Your own find** (the row pinned to one band at 1e-6) goes in too.

Take the reviewer's two rows from `scalar/review-limb-bounds` @ `5d06bd74ff4` by cherry-pick or by hand, as you see fit. If one fails on your head, that is a finding.

Merge `origin/main` in once, before your last runs: PR 10047 and PR 10097 are in it, and both touch `topo` and `geom-brep`. Then the runs of the common brief on that head, with the four outside checks (leave out `cut_cylinder`). Report by `send_message` to `@parent` with the head, what you ran, and one line per item above. The same reviewer reads the fix pass.

---

(SCALAR reviewer) PR 10086, frozen head 7fb19a65dd0 against base 3ebf657f557

# Verdict: APPROVE-WITH-FIXES

I found no false certificate that this PR introduces. What needs fixing is the account and the tests:
- Cone verdicts and bounds moved, and the PR does not say so (finding 1).
- Most tests that watched a spline limb's bound no longer see it (finding 2).
- Tracker rows are stale (finding 4).

My rows are on `scalar/review-limb-bounds` at 5d06bd74ff4, pushed.

## Findings

**1. MINOR, but fix before merge. DEMONSTRATED, sure. Limb 2's cone verdicts and recorded bounds moved, and neither the body nor the unit row says so.**
- The body's "What moved" speaks of a torus lever in the band. `work/scalar/projected-hull-bounds-are-operands-of-t-arithmetic.md:88` says no part stood on different sides of the band's zero in the two readings.
- I read the same random poses on both trees (seeds 11 and 12, about 1,416 readings): 66 went from refused to certified, and 56 of those are cones (30 at the Carrier locus, 26 at Face). None went from certified to refused.
- On the cones main read `√|f|` wherever the lever was in band; the head divides by it. Example: half-angle 0.0473, ruling 1.67e-7 off over [0, 0.367], ε 4.50e-7. The bound was 1.18e-6 (refused) and is now 4.09e-7 (certified).
- Recorded cone bounds move both ways: up to about 565× tighter and about 1,250× looser. The looser ones still cleared.
- No newly certified reading was under the sampled true distance.
- To reproduce: call `limb2_offset_sup` on that pose in both trees. The sampler that compared the trees is not pushed.

**2. MINOR, the main test gap. DEMONSTRATED, sure. The new `limb_sup` is held by one row among those I ran.**
- With `limb_sup` forced to 0, 411 of 412 selected `geom-brep` rows stay green. The only red is `a_shared_row_is_certified_per_wall::a_rim_on_both_walls_rows_is_a_certified_shared_row`.
- Dropping the recording at one site at a time stays green (406 rows) for the stated chart envelope, the plane × NURBS limbs, the NURBS × NURBS limbs and the on-pair incidence. Dropping the shared row's envelopes goes red, on that same row.
- Cause: some rows were not re-pointed, and others assert only what zero also meets.
  - `crates/geom-brep/tests/spline_pair_any_carrier.rs:805, 832, 871` still read `max_residual` alone. The row at 871 collects "bounds" that no longer include the limb's bound.
  - `m7_8_plane_nurbs_edge.rs:374` asserts only ≤ ε. `onpair_plane_nurbs.rs:381` and `crates/sweep/tests/onpair_rim_pcurves.rs:208` assert equality, which 0 = 0 meets.

**3. MINOR. DEMONSTRATED for what I ran, likely. No row was seen to hold that `EdgeErrors::of` reads `limb_sup`** (`crates/topo/src/cell_region.rs:658`).
- Reading 0 there leaves all `cell_region` rows green. 79 other `topo` rows also match the unmutated run; that run was cut off at 79 of 577.
- I did not run all of `topo` under this mutant. This is the one production reader, so dropping the read again would understate a trim's error silently.

**4. MINOR. BY-INSPECTION, sure. Tracker rows disagree with the change.**
- `work/scalar/certificate-bound-fields-hold-limb-bounds-as-t.md` is `open` and untouched, while the body says nothing is left of it.
- `work/spiricarm/limb-2s-band-decided-sheet-reading-omits-the-height-reading-beside-a-horns-cusp.md` appears to be met here (limb 2 now takes the least of the sheet's readings) and is untouched.
- `work/sect/a-section-components-ssi-certificate-is-held-bare-at-a-dual.md` and `work/pcert/fitted-certificate-kinds-told-apart-by-an-option.md:25` name `SsiCertificate<T>`, which no longer has a parameter.
- `work/pcert/a-face-limb-two-reading-clears-a-carrier-on-the-other-nappe.md:14` and `work/pcert/an-on-chart-net-through-a-double-cones-apex-ends-in-the-lever.md:31` cite `Meters::apex_part`, which this PR removes.

**5. MINOR. DEMONSTRATED green, reachability unsure. The refusal arms of `round_bound` (`projected.rs`) are unpinned.**
- Three mutants each leave the selected rows green: NaN read as a bound of 0, +∞ read as a bound of 0, and `OffsetRead::upper` answering 0 instead of NaN on a miss with no bound.
- So no selected row holds the body's "a lever that is not certified positive is still refused, as `SectorRefused { Lever }`" for a torus in limb 2.
- My sampler never reached these arms on the head: main gave 4 torus lever refusals in the two seeds, the head none. They may be unreachable from sound poses. If so, that belongs beside the arm; if not, they need a row, because the failure is a silent zero.

**6. NOTE. DEMONSTRATED, sure. Already on main, filed P2.** A Face reading of a cone whose window crosses the apex can certify a bound under the nappe's distance. In my samples it gave 5.5e-9 against 1.07e-5, passing at ε 9.0e-9. Both trees do it, with 13 such passing readings on the head and 15 on main over seeds 11 and 12. It is `a-face-limb-two-reading-clears-a-carrier-on-the-other-nappe`. My row leaves this pose out.

**7. NOTE. DEMONSTRATED green.** `certified`'s doc says the cone's apex reading "must not undercut a nappe's own reading". Taking the lesser of the two on a nappe stays green. It is the ground of finding 6's row, so a pin fits there.

## The 11 claims

1. **Limb 2 certifies nothing false: held on what I sampled, except finding 6, which main has too.** Ring tori with holes down to 5e-8 of the tube radius, apple and lemon sheets, and cones with windows from, short of and across the apex; ε 1e-12 to 1e-5; 601 samples a window. The committed row passed on seeds 1, 2, 3 and 11.
2. **Newly certified is right: held on the samples.** 0 of 66 are under the true distance. The movement is wider than disclosed (finding 1).
3. **No upper bound lowered or dropped: held by inspection.** I followed `ssi/certify.rs`, `edge_nurbs.rs`, `certify.rs` and `pcurve_cache.rs`. A NaN stalls its reader, and a missing bound returns its error once the floor is decided. Unpinned (finding 5).
4. **Readers of `max_residual`: held for production, falsified for tests (finding 2).** `EdgeErrors::of` is the only production reader I found, and `demos/tour/src/curvedcut.rs:283` takes both. I found no export, binding or stored form that reads it.
5. **Carried or compared certificates: held by inspection.** There is no `PartialEq` and one production struct literal, and transforms clone. `editor-core/tests/fixture/digest.rs` handles the field. I did not run the golden suites.
6. **Loop's tube read as before: falsified as worded, harmless in the samples.**
   - 60,000 poses away from the band: identical to main's corner reading.
   - 60,000 poses near it: about 3,800 differ, always between an in-band escalation and a decided answer, in both directions. None went from accepted to refused or back.
   - The cause is which end or corner is read first, not outward rounding, so the body's "2 decisions a piece, not 8" leaves out a visible effect.
   - A real-width frame at `Interval` does not arise: only `f64` has a lane here (`topo/src/props.rs:9767, 9920, 10094, 10278`).
7. **What `Sym` and a dual lose: held by inspection for the tube**, for the same reason. I did not trace replay or recourse consumers by running them.
8. **`tube_transversality` and `SsiCertificate`: held by inspection.** I found only tests and comparisons reading the field. Recording the upper end instead goes red.
9. **Trail shorter and only there: held on eight witnesses, otherwise not settled.**
   - Green on the head: `tube_ring`, `tube_arc`, `hollow_tube_elbow`, `pin_in_bore`, `revolves_on_one_axis`, `die_fillet`, `declared_tangency`, `path_sweeps`. The first six are green on base too; I did not run the last two there.
   - `a_cones_premises_are_on_both_vectors_as_often` is green on both and is stricter on the head. I saw no parity row loosened.
   - `cut_cylinder` passed my 900 s limit; a tracker row already gives it 41 minutes. The other witnesses would settle the claim.
   - These rows compare scalars within one tree. I did not diff trails between trees.
10. **Rows can go red: partly falsified.** Green mutants are in findings 2, 3, 5 and 7. Red as they should be: halving `round_bound`, zeroing either analytic limb, dropping the double cone's lever reading, a cleared bound of 0, and three mutants of `extents_along` (caught by the PR's own row).
    - Also green: refusing at part 0 always, reading the double cone without its lesser, and one limb's lower end taken for its upper. The first two change only a label or tightness. The third (`nurbs_limbs`' `worst`) is an unpinned rounding direction.
11. **Docs: mostly held.** The field docs of `Certificate`, `SsiCertificate`, `PlaneNurbsIncidence` and `OffsetRead` match the code. `onpair_plane_nurbs.rs` still describes its recorded residual as the lane's certified bound, which is now `limb_sup`.

## Style

Questions exercised: Q1 and Q4. By inspection. The first two matter most.

- **Q4, likely: tests that pass on an absent value.** `m7_8_plane_nurbs_edge.rs:374`, `onpair_plane_nurbs.rs:381` and `sweep/tests/onpair_rim_pcurves.rs:208` accept zero, which is also the field's "none ran" value. The class is every assertion on `limb_sup` that does not first say a limb ran. Finding 2 shows the cost.
- **`limb_sup` mixes two kinds of number, likely** (`crates/geom-brep/src/certify.rs:2465`). Its doc keeps bounds apart from measurements, yet the field also takes limb 1's on-locus maximum, which is a sampled reading. A shared row's sampled residual goes to `max_residual`, so the two fields do not split on the line that the doc draws.
- **`over_at` is partial, sure** (`projected.rs:3431`). It panics on a spindle sheet, and only prose says that a sheet never arrives. The callers I followed refuse a sheet first, so I found no way to reach it today.
- **Q1, likely: near-duplicate rows.** In `envelope_lemma_fuzz/projected.rs`, `a_spindle_bound_is_this_sheets_distance` and its `_at_interval` twin now both run `Meters<Interval>::certified`. The first no longer covers a separate scalar.

## Executed

- Limb 2 sampled on both trees; the tube probe at 120,000 poses.
- Twenty `geom-brep` mutants: three over 412 selected rows, the rest over 406 (six slow rows left out). Unmutated, the 412 pass.
- Four `topo` mutants on the `cell_region` and tube rows. The witnesses above.
- `cargo clippy -p geom-brep --tests` clean with my row in; `work.py lint` ok. I did not run clippy on `topo` with my row in.
- The unmutated `topo` lib run was cut off after about 1,048 passes, with one failure: `every_withdrawn_tolerance_stays_withdrawn`. Main has the same message filed (`work/green/main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency.md`). I did not run it on base.

**Not executed:** full suites of any crate, the three-ε runs, `sweep`, step import and export, `verbs`, doc gates. The body still lists its own runs as open, so they are not evidence yet.

## Deviations

- Disclosed (two halves in one PR, no new row filed): fine.
- Silent: the cone movement (finding 1), the near-band answers of the tube (claim 6) and the stale rows (finding 4).

## My rows

- `limb_twos_bound_is_over_the_true_distance` (`geom-brep`): fresh seed each run, about 4 s in a debug build. It goes red when the bound is halved or zeroed, and does not catch the mutants in findings 5 and 7.
- `an_extent_is_its_boxs_eight_corners` (`topo`): red under all three `extents_along` mutants.

**Brief discrepancy:** the briefs say commits on the rows branch carry no trailers; your task message said to end with the Claude-Session line alone. I followed the task message, so that commit carries that one line.
