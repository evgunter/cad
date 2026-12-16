# Review r1 of PR #9445

Frozen head reviewed: `284bc3960f7a3239b5d570e09dba0e55e2dfc9a5` (the PR head was still this sha when I finished). No comments or reviews on the PR, so nothing foreign to report.

## Verdict: CHANGES-NEEDED

The PR's own CI is red on the frozen head (lint and kernel jobs, all from this PR's changes) and the PR body does not say so. Beyond that, `Apart` has a by-inspection soundness gap at the cell-depth floor, one new row is vacuous, and both mutants the PR calls unpinnable are in fact distinguishable.

No unsound `Apart` was observed in any probe.

## Findings

**1. MAJOR — CI is red on the frozen head from this PR's own changes. DEMONSTRATED (run 49717936949).**
- `scripts/gates/engine-leaves.sh`: "RAISED names-boolean crates/topo/src/clearance.rs: 0 -> 1" (`[topo.homes]`). The only engine-ish name whose count rose from zero is `Apart` (0 -> 6), so the site is most likely the new `Least::Apart` at `crates/topo/src/clearance.rs:4264`; I did not pin the exact line.
- `scripts/gates/escalation-discards.sh`: "crates/topo/src/clearance.rs 1" is not in `escalation-discards.counts`. The site is the `Err(_) => {}` arm at `crates/topo/src/clearance.rs:4406`.
- `from-f64-allowlist STALE: crates/topo/src/clearance.rs:4333`: the marker covers no site.
- Kernel job: "slow-set entry matches no test: topo: narrow_faces_rows::a_face_narrower_than_the_band_is_refused_by_tier_3_a_distance_or_the_budget". The test was renamed and `.config/nextest.toml:38` and `:1435` were not updated.
- Kernel job: the renamed test `…_or_its_bracket` costs 0.439 s against the 0.25 s bar for added or edited tests.
- The lane's green runs (49698369002, 49698397143, 49698421892) are on this sha but are probe runs, not the gates. The PR body does not mention the red jobs.

**2. MAJOR — `Apart` can be read from a lower end that forgets unsplittable leaves. BY INSPECTION (not reproduced).**
- `crates/topo/src/clearance.rs:4383` puts a pair that cannot split into `leaves`, which is reset every level; `:4390` then does `lower = lower.max(cells)`.
- Failure scenario: a mixed level where one cell pair hits `Uncut::Floor` with a non-positive `lo` while its siblings split on. At the next level that leaf is no longer in `cells`, so `lower.max(cells)` can rise above it and `read` returns `Apart` for a pair one of whose cell pairs was never separated.
- It needs the floor reached within 4096 pairs (a small public `Budgets::max_cell_depth`, or very unequal faces) and an upper end that is `None` or above the band.
- The sibling `min_separation` carries `self.floor = self.floor.min(sep.lo())` persistently for exactly this; `least_distance` does not. The doc claim that each end is a true bound over cell pairs not decided Outside is therefore not what the code computes.
- My fuzz did not hit it: planes against dome, cone and sphere, and cylinder wall against the same, depths 1 to 11, 0 `Apart` out of roughly 6,500 reads (runs 49722689381, 49724461638). That fuzz never reached a mixed floor level, so it neither confirms nor clears the hole.

**3. MAJOR — the "stall always `AtBand`" mutant is pinnable, and it is not benign. DEMONSTRATED (run 49722689381).**
- With the stall edge forced to `AtBand`, the PR's row `touching_faces_with_no_witness_at_their_root_are_split` (aligned touch) stays green, as the PR says.
- Three near variants turn red-worthy: touching bricks offset 0.3 gives `AtBand((0.0, 0.05))` and `pair` refuses `BandGap{separation:(0.0, 0.05)}`, ending the ask; pierced gives `BandGap (0.0, 0.05)`; pierced with offset gives `BandGap (0.0, 0.15)`.
- Real code reads `Open` and splits in all four. So the mutant turns touching and crossing pairs into a band refusal instead of handing them to the walk, and a one-line variant of the existing row catches it. By the brief's own rule it must be pinned.

**4. MINOR — the supports'-gap-at-its-hi mutant is distinguishable, by payload. DEMONSTRATED (run 49724886560).**
- Axis-aligned bricks: the supports' gap has `lo == hi` in every case tried (run 49722689381), so nothing distinguishes there.
- Turned pose (axis (1,2,3), angle 0.7): the gap is `(9.999998384913053e-9, 9.99999838491306e-9)`, width 8.3e-24, in all 121 ulp steps around K·ε. The real read and the mutant read differ in all 121: `AtBand((9.999998384913053e-9, …))` against `AtBand((9.99999838491306e-9, …))`.
- A row asserting the refusal's `separation.0` equals `support_separation(..).lo()` at a turned pose would catch it. No case flipped the variant (`Apart` against `AtBand`): the pose's rounding (1.6e-15) swamps the 5-ulp window at unit scale.

**5. MINOR — `coaxial_walls_in_the_band_are_not_parted_by_their_bracket` is vacuous. DEMONSTRATED (runs 49722689381, 49724886560).**
- The row asserts `assert_ne!(got, Least::Apart)` in `mod bracket_rows` (`crates/topo/src/clearance.rs:11512` onward).
- Coaxial walls read `Open` at every gap I tried, from 5.5e-9 to 0.3 m (14 values), so the row passes at any gap and pins nothing about the band.
- Cause, from the trace: the windows are the full period, the root lower end is 0, and it stays 0 for three levels (spent 1, 3, 7 pairs), so the two-idle-level stall fires with 7 of 4096 pairs spent. The bracket never parts or types this curved pair; it falls to the walk as on main (safe, no regression).
- Consequence for the PR's claim: the bracket only does work past the root for pairs whose lower end rises every two levels, which in practice means near-planar pairs.

**6. MINOR — a stall can fire while the true gap is above the band. BY INSPECTION.**
- `crates/topo/src/clearance.rs:4408` feeds `Descent` the width `hi - lower`, with `PATIENCE = 2`. The split alternates cells and axes, so two consecutive levels can refine a direction that does not bind (the axial direction of a cylinder, say).
- If `lower` sits in (ε, K·ε] across those two levels, the result is `BandGap` for a pair that deeper refinement would part. I did not produce one: every curved case stalled with `lower` at 0 and read `Open`.
- The Display text "refinement no longer narrows it" (`:984`) and the `shell.rs:878-935` words "stand at / near the band's width apart" claim more than a bracket like `(3e-9, 0.187)` shows.

**7. MINOR — a `BandGap` at an earlier pair ends the ask before a crossing main would report. DEMONSTRATED (run 49722689381).**
- One body holding an in-band slit ring and a crossing, ring built first: with the bracket the verdict is `Refused(BandGap{separation:(4.99e-9, 9.0e-4)})`; with the bracket disabled (as main) it is `Crosses(Coincidence…)`.
- With the crossing built first, both read `Crosses`. So the verdict depends on build order, and a refusal replaces a crossing verdict main reaches.
- This is the first-finding rule (`AtRefusal::End`) working as designed, and a refusal is not a wrong verdict; but claim 4 ("cannot mask a crossing or walk verdict main would reach") is false as worded. The PR body should say it.

**8. NOTE — the walk budget and `Open` behave as claimed. BY INSPECTION, with one demonstration.**
- `Open` sets `split.below = true` as before; `Apart` goes through `discharge()`; bracket work appears in no receipt.
- Side-by-side pads with tops K/2 apart in height and 0.1 mm to 10 cm apart laterally read `Apart` directly (run 49726717818) and `Embedded` in the full ask with and without the bracket (run 49725240076); in the full ask the root boxes decide and the bracket is never reached.
- Dropping `sh.is_empty()` at `:3161` is green for the reason the PR gives: shared-edge pairs have a lower end near 0 and read `Open`. It costs time only.

**9. NOTE — census. Partly DEMONSTRATED (run 49697365473, on sha 619f50f2, not the frozen head).**
- `clearance.rs` (65, 22) matches. The one red there is `injective.rs` 427 against a pin of 417, a file this PR does not touch.
- By inspection the new reads are 5 in `lower_end` (`:4433`) and 3 in `bracket_witness` (`:4457`), each behind `is_certified()`.

**10. NOTE — the new refusal texts are pinned by no row.** `crates/editor-core/tests/clearance_refusals_say_what_they_found.rs` pins the other variants' text and has nothing for `BandGap` or `BracketBudget`. BY INSPECTION.

**11. NOTE — docs.** `docs/DESIGN.md` is unchanged and nothing in it is changed by implication that I found. `docs/ERROR-DESIGN.md` has no `EngineRefusal`-specific clause for the variants to violate. EMBEDCORNER decision (2) names only the band refusal; `BracketBudget` rests on `[tolerance.measure]`.

## Style

Questions exercised: Q1 to Q7. Q8 only in part: `crates/topo/src/clearance.rs` is about 13.9k lines and I read the bracket section, `pair`, `min_separation` and the header, not the whole file.

- **S1 (Q1, sure)** `crates/topo/src/clearance.rs:4457` — `bracket_witness` is a near-verbatim copy of `Bracket::witness` at `:4146`. The two will drift, and the file already shows what that costs (S2).
- **S2 (Q1, sure)** `crates/topo/src/clearance.rs:4322` — `least_distance` is a second bracket walk beside `min_separation`. They have already drifted at exactly the floor handling behind finding 2. This is the class; `bracket_witness` is one instance of it.
- **S3 (Q2, sure)** `crates/topo/src/clearance.rs:11504` and `:11736` — the new `bracket_rows` module was inserted in the middle of `first_finding_rows`' doc comment. "The stop at two sites no built body reaches…" now heads `bracket_rows`, and "/// verifier declines." is stranded on `first_finding_rows`.
- **S4 (Q2, sure)** `crates/topo/src/clearance.rs:4333` and `:4455` — a stale `// from_f64: concrete` marker (the gate flags it) and a `// bounds: quadrature — M5 PR 11…` marker copied onto a function it does not describe.
- **S5 (Q2, sure)** `crates/topo/src/share_nothing_rows.rs:253` and `:326` — leftover `eprintln!("STACKED…")` and `eprintln!("PIERCED…")` debug prints in committed rows.
- **S6 (Q1, likely)** `crates/topo/src/share_nothing_rows.rs:29`, `:57`, `:213`, `:281` — `Pose`, `asked!`, `tol()` and `band()` duplicate `crates/topo/src/narrow_faces_rows.rs:59` and `:105`, and `stacked_at!` and `pierced_at!` are near-identical to each other.
- **S7 (Q3, sure)** the re-pinned rows in `crates/topo/src/narrow_faces_rows.rs`, `crates/topo/src/revolved_notch_bodies/rows.rs` and `crates/sweep/tests/self_intersection_proves_injectivity.rs` accept `BandGap | BracketBudget`. A disjunction lets either refusal stand in for the other, so none of them pins which one the body gets.
- **S8 (Q3, likely)** `crates/topo/src/share_nothing_rows.rs` — the stacked and pierced rows are decided by the root verifier before the bracket is reached, so they cannot fail because of the bracket they sit beside. The floor-leaf arm at `clearance.rs:4383` has no row at all.
- **S9 (Q1, likely)** `crates/topo/src/clearance.rs:733` — `Sliver` and `BandGap` are now two spellings of an in-band share-nothing pair: a root terminal sliver still gives `Sliver`. The in-band predicate `zero < lo && lo <= k` is also written out five or more times with `<` and `<=` varying.
- **S10 (Q4/Q5, likely)** `crates/geom-brep/src/descent.rs` header still says "Three loops" after gaining a fourth user, and the `clearance.rs` module header does not mention the bracket. The three-refusal-sites row says the Sliver site may now be unreached without settling it.
- **S11 (Q6, likely)** `crates/topo/src/clearance.rs:4259` — `DEFAULT_MAX_BRACKET_PAIRS` is justified by a measured claim ("stalls in a few levels") with no guard holding it, and it sits outside `Budgets`, where the other budgets live.
- **S12 (Q7, unsure)** `crates/geom-brep/src/descent.rs` / `lib.rs` — `Work` and `PATIENCE` were made `pub` along with `Descent` and `Stop`, though the bracket uses `Descent<()>` fed a width and seems not to need them.

## Runs

Mine (all on probe branches based on the frozen head, now deleted):
- 49721227518 — compile failure of my own probe; no data.
- 49722689381 — coaxial gaps, hi-mutant on aligned bricks, stall-edge mutant, plane fuzz, crossing-beside-band-gap.
- 49724461638 — curved fuzz.
- 49724886560 — coaxial trace, ulp scan at a turned pose.
- 49725240076 — pads through the full ask.
- 49726717818 — pads through `least_distance` directly.

Consulted:
- 49717936949 — PR CI on the frozen head.
- 49697365473 — census.
- 49698369002, 49698397143, 49698421892 — the lane's final rows.
- 49696506137, 49672532067, 49672559352, 49664997394 — the lane's mutant runs, all on earlier shas.

## Housekeeping and usage

Probe branches `embedwalk/review-9445-r1-probe`, `-probe2` and `-probe3` are deleted, and the workspace `/home/evan/.local/share/cad-work/review-9445-r1` is removed. Nothing was pushed to, commented on or merged in the PR. Wall time was roughly 2.5 hours; token usage is not known.