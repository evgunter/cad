# Review r2 of PR #9445

Head reviewed: `284bc3960f` (frozen). All line numbers are at that head.

## Verdict: CHANGES-NEEDED

`least_distance` parts a pair that stands inside the band (finding 1, demonstrated). It happens only at a non-default depth floor, and the fix is small, but it falsifies the PR's Soundness section as written. The other findings are fixes to rows, docs and wording.

## Findings

### 1. MAJOR — `Apart` is returned over a leaf the depth floor refused to split. DEMONSTRATED.

`crates/topo/src/clearance.rs:4359` (`leaves`/`halved` reset per level), `:4383` (`Err(_) => leaves = leaves.min(lo)`), `:4390` (`lower = lower.max(cells)`).

- **Mechanism.** A pair `split` refuses (its larger cell at `max_cell_depth`) counts in `leaves` for that level only. The next level's `cells` is the minimum over the pairs still being halved, and `lower` takes the max. Once the remaining pairs resolve Positive, `lower` rises past the band and the forgotten leaf's own bound (still under K·ε) is gone. The doc at `:4294-4295` ("each end a true bound, so the narrower of two is") does not hold for the lower end.
- **Why uniform windows hide it.** On planes and cylinder walls every pair of a level has the same cell depths, so all reach the floor together. A cone's cells differ in diameter, so one level mixes floor leaves and pairs still splitting.
- **Witness.** `cone_cap(π/4, z = s)` against side face 0 of a `prism_z` rectangle, ε default (zero 1e-9, K·ε 1e-8). Run 49728385815:

| Placement | Sampled least distance | `max_cell_depth` 7 | `max_cell_depth` 40 |
|---|---|---|---|
| trial 8914, s = 2.755e-7 | 5.37e-9 (0.54 K·ε) | `Apart`, "lower end" 1.089e-8 | `AtBand((5.05e-9, 3.05e-8))` |
| trial 3079, s = 1.816e-6 | 8.17e-9 (0.82 K·ε) | `Apart`, "lower end" 1.0196e-8 | `AtBand((8.15e-9, 2.71e-8))` |

  The sampled distance is an upper bound on the true one (2001 × 7200 cone points against the rectangle, closed form).
- **Through the question's own `pair`** at depth 7 (verifier confirming nothing, as in `touching_faces_with_no_witness_at_their_root_are_split`): `discharged: 1, splits: 0`, no refusal. With the bracket switched off the same pair splits (`splits: 1, next=2`), which is main's behaviour.
- **How often.** Run 49726483066: 45,000 asks at depth floors 3–7 gave 2,546 `Apart`s over a dropped non-positive floor leaf. In 11 the returned lower end exceeds a sampled distance (worst: 3.3e-2 against 1.5e-5). In 3 the sampled distance is in the band.
- **Reach.** Not reproduced at the default depth 40: those placements read `AtBand` or `Open` at depths 8–40. `Budgets::max_cell_depth` is a public dial, and rows pass 0 and 6 (`crates/editor-core/tests/m10_5_clearance_interval.rs:637`, `:1569`). I did not show it unreachable at 40; the stall usually ends the bracket first.
- **Fix shape.** `min_separation`'s `Bracket` already carries the invariant: `self.floor = self.floor.min(sep.lo())` for a pair the walk cannot split (`clearance.rs:4102-4108`, `:4206-4212`). `least_distance` re-implements that walk without the floor. No row reaches a mixed level; a cone row at a small depth floor would pin it.
- **Exact parameters** (shortest round-trip), tuple order `(scale, phi, d, len, along, (z0, z1))`:
  - trial 8914: `(2.7554852800285763e-7, 1.3975107561531166, 0.00000007552430114183981, 0.00000012103425557726685, -0.00000002235795998518766, (0.00000013185981049414406, 0.00000032114197269803295))`
  - trial 3079: `(1.8160154240288191e-6, 1.44177963139107, 0.0000005907977804583563, 0.0000007687339315733072, -0.00000014348405954971215, (0.0000008717497855175027, 0.0000020228045629618895))`
  - Rectangle: `t = (cos φ, sin φ)`, `n = (−sin φ, cos φ)`, `p0 = −d·n + along·t`, `p1 = p0 + len·t`, `w = 0.5·scale`; profile `[p1, p0, p0 − w·n, p1 − w·n]` over `(z0, z1)`.

### 2. MINOR — the supports' gap at its hi can be pinned, so it must be. DEMONSTRATED.

`clearance.rs:4425-4433` (`lower_end` and its doc).

- A direct row on `lower_end` over coaxial walls (radius 1 and 1.1), halved down a split chain, asserts `lower_end == gap.lo()` wherever `gap.lo() > boxed.lo()` and `gap.lo() < gap.hi()`.
- Green on head (run 49720831305). Red on the mutant `gap.hi()` (run 49722884117: level 8, `left: Some(0.016267485762413887)`, `right: Some(0.01626748576241387)`).
- A pair where the two ends differ materially cannot be built. `support_gap` (`clearance.rs:6601-6616`) forms the gap from two `from_f64` endpoints over a thin norm, so its ends differ by rounding on every pair.
- So the doc's "No built pair yet tells the two ends apart" misstates the reason: no pair ever will beyond ulps, and a bit-exact row tells them apart today.

### 3. MINOR — the "stall always `AtBand`" mutant is a wrong refusal no row catches. DEMONSTRATED.

`clearance.rs:4409-4416`; PR body Mutants table ("green: turns an `Open` into a typed refusal, never parts").

- With `edge = true`, coaxial walls 30 K·ε apart read `AtBand((0.0, 3.0000000039720486e-7))`: a `BandGap` with lower end 0 on a pair far past the band.
- All eight existing `bracket_rows` and `share_nothing_rows` rows in the run stay green; my row asserting `Least::Open` is red (run 49724971478).
- `coaxial_walls_in_the_band_are_not_parted_by_their_bracket` (`:11637-11656`) cannot catch it: it asserts only `assert_ne!(got, Least::Apart)`.
- The `sh.is_empty()` green-mutant argument holds by inspection today (faces that meet have a lower end ≤ 0). With finding 1 unfixed that gate is also what keeps edge-sharing pairs away from the hole.

### 4. MINOR — the PR body and `Least::Open`'s doc omit the commonest `Open`; on cylinder walls the bracket decides nothing. DEMONSTRATED.

PR body "Claim"; `clearance.rs:4275-4278`, `:4311-4314`.

- A cylinder wall's window is the whole turn (`u = (-5e-324, 2π)`, run 49722797565). The first levels read lower end 0, two rounds are idle, and the bracket stalls to `Open`.
- 80 coaxial-wall cases, all `Open`: radii 1 to 1e-6, gaps 1.1–30 K·ε, arcs 3e-4 to 1.2 rad (runs 49720831305, 49722797565).
- So a share-nothing cylinder pair in the band still goes to the walk and its pair budget. "No longer spend the walk's pair budget" holds for the pairs the rows build (planes, the notch), not in general.
- The stated `Open` causes are a coincidence within ε, an uncertified bound, or no upper end. The observed one is a lower end still at zero when the stall fires.
- The coaxial row therefore never reads a curved pair's support gap above zero, so it pins nothing about the supports on non-plane faces.

### 5. MINOR — `BandGap`'s wording claims more than a stalled bracket shows. Part DEMONSTRATED, part BY INSPECTION.

`clearance.rs:728-732`, `:992-999`; `crates/topo/src/shell.rs:881-883`.

- **By the PR's own row:** `a_turned_slab_a_hair_over_the_band…` pins `BandGap` on a slab whose true gap is K·ε·(1+1e-9), above the band. That is the decided reading for a bracket holding the edge, but "cannot fire while the true gap is above the band" is false to the letter.
- **By inspection:** the stall is two consecutive levels that do not narrow `hi − lower`, and one level halves one cell on one axis. Two idle levels show nothing about the axis that matters, yet the text says "refinement no longer narrows it".
- **Not reproduced materially.** My coaxial attempts all read `Open` (finding 4). It would need tightly windowed curved faces such as NURBS.
- **Demonstrated at a small depth floor:** the stop also fires on exhaustion. Cone against a brick face K·ε/2 apart at `max_cell_depth` 0 reads `BandGap (4.99e-9, 1.118)` where main reads `Budget(Depth { max_cell_depth: 0 })` (run 49720831305). The lower end is truly in band, so only the stated cause is off.
- `shell.rs:881` says "stand at the ambiguity band's width apart" for brackets such as `(3.0e-9, 0.187)`. The P2 row covers the loose upper end; the user-facing words do not hedge it.
- `BracketBudget` is typed honestly by inspection (`:4351-4357`): it needs the previous level's read to straddle and the lower end strictly in the band.

### 6. NOTE — claims that held

- **Census.** Run 49697365473 reads `clearance.rs` 65/22 on both sides and `injective.rs` 427/176 counted against 417/176 pinned. The PR does not touch `injective.rs`. The 8 new reads (`lower_end` 5, `bracket_witness` 3) each sit behind `is_certified()`. Both `from_bounds` rebuilds take ends that came from behind those checks.
- **Mutants sampled.** 49664997394, 49675071330, 49696446936 and 49696533023 are red on the rows the PR names. 49696506137, 49672532067 and 49672559352 are green as stated.
- **Sound by inspection** (confidence: likely): the `Outside` skip, pruning on `lo >= hi`, an upper end from `OnEdge`/`OnVertex` stations, and an inverted bracket (reads `Open`).
- **Crossing and touching pairs.** They cannot be parted except through finding 1; the lower end stays ≤ 0 while their pair is counted.

### 7. NOTE — no row pins the new refusals' words

`EngineRefusal::BandGap` and `BracketBudget`'s `Display`, `payload` and `name` (`clearance.rs:888-907`, `:944-945`, `:984-1018`) have no row. Their siblings are pinned in `crates/editor-core/tests/clearance_refusals_say_what_they_found.rs:161-219`. BY INSPECTION.

### 8. NOTE — E7's sentence and the two variants

`docs/ERROR-DESIGN.md` E7 says a pair neither certified, separated nor shown to cross "is split, and refuses typed at the walk's budgets". A share-nothing pair can now refuse unsplit, at the bracket's own budget or stall. The variants fit E7's `Refused { sliver | budget }`. DESIGN.md and the READMEs are untouched; this one sentence moved by implication. BY INSPECTION.

### 9. NOTE — work the receipt does not show

A root share-nothing pair can read up to 4,096 bracket pairs that `CellReceipt` does not count. `Apart` is recorded as one discharge at the root cells' diameter (`clearance.rs:3238-3243`). The door's work is no longer bounded by `max_cell_pairs` alone. BY INSPECTION.

## Style

Questions exercised: Q1 (prose sweep and constants grep over the diff), Q2, Q3, Q4, Q5, Q6, Q7. Q8 only in part: I read the new code and its callers in the 14k-line `clearance.rs`, and `share_nothing_rows.rs` whole, not `clearance.rs` end to end.

- **S1 (Q1, sure).** `least_distance` with `bracket_witness` (`clearance.rs:4322-4496`) is a second branch-and-bound beside `min_separation`'s `Bracket` (`:4102-4234`). `bracket_witness` is `Bracket::witness` nearly line for line; the doc says "as `min_separation`'s is". The copy dropped the original's floor, which is finding 1. Class: any other invariant `Bracket` holds that the copy re-derives, such as its poison handling and `overflow` pricing.
- **S2 (Q2, sure).** The new module was spliced into the middle of a doc comment. `clearance.rs:11504-11506` ("The stop at two sites no built body reaches … and a witness the") now heads `bracket_rows`' doc, and `:11736` ("/// verifier declines.") is all that documents `first_finding_rows`.
- **S3 (Q2/Q6, sure).** `lower_end`'s doc (`:4425-4431`) carries a measurement claim in place of a row, and the PR body discloses it with no work row. Finding 2 shows the row exists.
- **S4 (Q3, sure).** `two_faces_that_share_nothing_and_touch_are_found_crossing` and `…_cross_are_found_crossing` (`share_nothing_rows.rs:276`, `:348`) say "Red where the pair is parted", but their docs say the bracket is never asked. They pin the root verifier, not the bracket.
- **S5 (Q3, likely).** `narrow_faces_rows` and `revolved_notch_bodies` accept `BandGap | BracketBudget` for every dip and pose. A row cannot go red if the two are swapped, though the doc says which pose reads which.
- **S6 (Q7, sure).** `eprintln!("STACKED …")` and `eprintln!("PIERCED …")` are left in `share_nothing_rows.rs:253`, `:326`.
- **S7 (Q5, likely).** `crates/geom-brep/src/descent.rs:4-12` still says "Three loops answer both here" and "every stop of the three loops goes through" `Descent::stop`. A fourth consumer is added that does not pass its wall through `stop` (`rounds.stop(next.is_empty(), None::<()>)`; the budget is checked at the next level's top). Precedence holds by ordering, not by the home the header names.
- **S8 (Q7, likely).** `geom_brep::descent` became `pub` wholesale (`Work`, `Stop`, `PATIENCE`, `Descent`) so that `topo` can count two idle rounds. `Work` and `Stop::Wall` are unused there, and the tracked "bound" is a bracket width, not the certified bound the type's doc describes.
- **S9 (Q7, unsure).** `PATIENCE = 2` was argued for loops whose round refines the whole object. Here a round halves one cell of one face on one axis, so two idle rounds are weaker evidence (findings 4 and 5).
- **S10 (Q7, likely).** `BracketBudget.max_bracket_pairs` is always `DEFAULT_MAX_BRACKET_PAIRS`; only rows vary `max_pairs`. `4_096` is also `narrow_faces_rows`' walk pair budget, a different quantity with the same literal.
- **S11 (Q4, likely).** `crates/editor-core/src/clearance.rs:89-94` enumerates the engine's refusals ("a terminal sliver, a named budget, … and the injectivity question's three"). That count is stale with two more. The doc rotted; the code is right.
- **S12 (Q6, likely).** "The gate witnesses were not re-measured after the budget arm" is disclosed with a reason and no schedule.
- **S13 (Q5, likely).** The slab row's close says the shape "two faces that share nothing at the band's width" is closed. For cylinder-wall pairs it is not (finding 4), and no row is filed for them.
- **S14 (Q7, unsure).** `(max_cell_depth, max_pairs)` hands the walk's depth dial to a loop with a different split rule (`Axes::Relative` against the walk's `Axes::Metric`). The floor means something different there, and finding 1 lives at that seam.

## Runs

**Mine** (probe branches were based on the frozen head and are deleted):

| Run | Result | What it shows |
|---|---|---|
| 49720156384 | compile error | nothing |
| 49720831305 | red by design | cone against brick; coaxial walls all `Open`; the gap-lo pin row green on head |
| 49722797565 | red by design | coaxial cone and wall, narrow arcs: all `Open`; wall windows are the full turn |
| 49722884117 | red | gap-hi mutant caught by the pin row |
| 49724822398 | red by design | first search: 1 `Apart` over a dropped floor leaf in 12,000 asks |
| 49724971478 | red | stall-always-`AtBand` mutant: my pin row red, the PR's eight rows green |
| 49726388263 | cancelled | superseded |
| 49726483066 | red by design | focused search: 2,546 / 11 / 3 |
| 49728385815 | red by design | witnesses one by one, and through `pair` |

**PR's, read:** 49697365473 (census log), 49664997394, 49675071330, 49696446936, 49696533023 (failing tests listed); the other cited runs checked for conclusion and head only.

## Housekeeping

- The PR has no comments or reviews, so nothing foreign to report.
- Probe branches `embedwalk/review-9445-r2-probe`, `-gaphi` and `-stallmut` are deleted; the workspace is removed.
- Usage: about 1 h 25 min wall (04:27–05:52 UTC). Tokens not known.
- Not done: a whole-file read of `clearance.rs`; a default-depth reproduction of finding 1; a material above-band `BandGap` (finding 5); an end-to-end `embedded` run of the witnesses. They went through `least_distance` and `Bound::pair` directly.
- Probe code is not preserved. The parameters in finding 1 and the row shapes in findings 2 and 3 are enough to rebuild the three rows.
