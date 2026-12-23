**Verdict: APPROVE-WITH-FIXES.** Head 09db40675f. No MAJOR: I found no wrong clear, no wrong refusal, and no part that main decides and this head leaves undecided or refuses. The fixes are cost statements that are false, two rows, and stale prose.

**The gate has not tested this head.** The PR is a draft. The CI run on this SHA says `success`, but its test, lint, interval and slow-set jobs were skipped, and the PR body says its counts are still to come. The verdict needs a real run first.

Probe branch: `embed/rest-feet-run-review-d5ff0a` @ 15ad6b0317. It holds `feet_probe.rs` (fuzz, cost rows, main's two readings copied in) and every mutant behind `MUT=<name>`.

## Main evidence
A differential fuzz of `by_feet` against main's `by_projection` + `by_placement`, and against a closed-form distance.
- **Faces:** square, 4-band slot and tongue, needle, seamed drum, cylinder sheet, torus outer and inner patches, sphere caps under and over half, cones of 20° and 80°; an uncertified cube in some runs.
- **Parts:** points, lines, arcs, cubics; lengths and offsets from under a band to unit size; at rest and moved.

| 5,376 parts whose trim is past the band | |
|---|---|
| wrong verdicts, either reading | 0 |
| decided by main's two and not by the feet run | 16; the cells then decided every one |
| decided by the feet run and not by main's two | 1,182 |
| decided by neither | 152 (not taken on to the cells) |

- Runs were at ε 1e-9, 1e-6 and 1e-12, on `f64` bodies only. Main's placement was capped at 3,000 pieces here, so 1,182 overstates the gain and 16 is a lower bound. The cost rows below use main's full 65,536.
- Three early seeds are left out of the count. One of them reported a wrong `InBand`; that was a fault in my oracle (duplicate samples), confirmed by hand: the curve does cross the face.

## MINOR
**M1. "Tens of pieces" and "a band or two off" are false beside a curved trim (claim 11).** DEMONSTRATED. Class: doc. `part_distance.rs:410-418`, the PR body, the tracker row.

A whole circle on the drum's own cylinder, R = 1, moved (new / main; asks of the face's door, one or two a piece):

| gap to the rim | new | main |
|---|---|---|
| 1e-3 (100,000 bands) | clear, 665 asks, 0.63 s | clear, 3,080 asks, 0.30 s |
| 3e-4 | clear, 1,433 asks, 1.57 s | clear, 8,192 asks, 0.74 s |
| 1.7e-4 | clear, 1,433 asks, 1.73 s | clear, 16,384 asks, 1.80 s |
| 1.3e-4 (13,000 bands) | `AtBand`, so refused | `AtBand`, so refused |

- The dear zone starts at tens of thousands of bands, and a full turn is handed on, then refused, from about 1.3e-4 of the radius. Main refuses there too, so this is no regression. I looked for a gap that main clears and this head does not, on the drum and a sphere cap from 1e-3 to 1.3e-4, and found none.
- The new reading takes up to 3 times main's time on some of these parts.

**M2. The stated cost bound leaves out the stops.** DEMONSTRATED. Class: doc. `injective/near_run.rs:22-31` says a part costs at most `1.5·RUN_CUTS` cuts and `FEET_PIECES` pieces. A piece can read two sets, each against every stop, at up to 64 cuts a stop, so the stop count belongs in the bound. A circle about a 160-gon in its plane, 1e-6 off, takes 15.3 s against main's 6.1 s, and both refuse. At 1e-4 off the new one clears in 7.9 s where main refuses after 5.9 s.

**M3. The slot row cannot go red for the reason it gives.** DEMONSTRATED. Class: test gap. `feet_rows.rs:301`, "Red where a stop is dropped". It stays green with every stop dropped, with every arc dropped, and with the first arc dropped. Each part there is one straight piece whose own station places it. Dropping only the first arc is red in `cell_region`'s own rows and in no feet row.

**M4. The box of the feet has no row.** DEMONSTRATED. Class: test gap. With the second set of `feet_of` switched off, everything I ran stays green. Half of `feet_of` could be broken, or be unneeded, and nothing would say so.

**M5. No row found reads that `trim_low` is a bound from below.** DEMONSTRATED that the mutant survives; the harm is BY-INSPECTION. Class: test gap. Taking the near run's high end in `read_to_face` survives the unit and body rows I ran. `trim_low` now also clears stops, as `apart`, so a value too high clears a stop wrongly. `feet_rows::read` computes its own, so it never sees the caller's.

**M6. Prose the change made stale.** Class: doc.
- `clearance.rs:710-711`: the band site still decides "a quarter of a carrier's reach (whether placement reads it)". That decision is gone.
- `cell_region.rs:779`: "each stop that clears does so at its first reading, with no cut". On this head stops clear after up to 9 cuts (14 such clears in the rows I ran). I did not check whether it held on main.
- `cell_region.rs:823`: `near_region_lifted` "checks both halves"; `near_is_free` does now.
- `cell_region.rs:966`: "or a path of the chart" describes a caller that does not exist.
- Five open rows still cite the deleted functions: `a-part-past-the-band-beside-a-plane-faces-trim-…-when-turned`, `a-rests-head-stops-short-…`, `an-undecided-cells-station-…`, `the-plane-part-reading-…`, `the-part-ask-costs-twenty-to-thirty-times-…`.

## The claims
1. **Held.** By argument and fuzz, inner torus, needle and slot included. The clear is good to within the stop's error, as the doc says and as main's was. I built no trim that lies off its carrier by its error.
2. **Held**, by argument and fuzz. Both cone forms, the pole and the inner torus were drawn; the parts included smooth cubics, but no spline with a crease.
3. **Held.** The near set holds every nearest point of a shared end. Where the foot is not unique, the box does not evaluate or fails the strict nearer-line test, so it never stands for only one of them.
4. **Held.** Handing the side on past a high piece is red in two rows.
5. **Held.** `trim_low` is used only for the part itself, never for its projection or its feet. Using it for either is red (`a_trim_with_no_error_of_its_own…`).
6. **Held.** A gap within the band puts the station in the point's own connected set, which misses the trim, so the station is on the face.
7. **Held** for the drum: across the seam, and a whole turn. A seam read as trim is red. A closed surface with no other edge does not reach this reading unless a vertex gives it a trim; by reading only.
8. **Held where compared.** All 16 lost parts were decided by the cells. The windows read through a motion are by reading only.
9. **Held**, by reading: the cells already use the same root box in the same frame. Removing it is red.
10. **Held.** Old and new `near_region_lifted` were run side by side on over 37,000 asks (stratum, cell-region, rest and vertex-alone rows, `Interval` ones included), all identical.
11. **Falsified as worded**: M1, M2. Elsewhere the gain is large. A planar cubic 1e-5 off an edge clears in 0.45 s where main refuses after 7.3 s, and a 40-gon's circle clears at every gap tried where main refuses from 1e-4 down.
12. **Partly**: see Mutants.
13. **Partly**: M1, M2, M6. The module's first page does not describe the reading order: it names neither the window test nor the feet run. It is unchanged from main, which left placement out too.

## Mutants
- **The author's, red again:** side handed on past a high piece; unplaced run read as clear; all stops dropped; arcs dropped; set read at no reach; an errorless stop read at none; every carrier taken as one piece. I did not re-run "the cone read with no reach of its own".
- **The author's two disclosed survivors still survive:** one piece at the band; the cone's nearer line. My attempt to part them by fuzz stopped at the panic below, so it says nothing.
- **Mine, red:** `Inside` read as clear; window test removed; `trim_low` used for the projection, and for the box; seam read as trim. The near set at half its reach is red in `cell_region`'s rows only.
- **Mine, green:** box of the feet off (M4); `trim_low` from above (M5); station's distance not held in the set; one station tried instead of eight; steep cut removed (cost only); vertices dropped (near equivalent, since edges carry their ends).

## NOTE
- **N1. A panic near a cone's apex, already on main and tracked** (`a-cone-rulings-direction-is-rounding-near-the-apex`). The fuzz hit it through `side_of_station`. Compared directly, main's path panics at 4 of 20 placements and this head at 2 of the same 4. Not this unit's.
- **N2.** `stop_clear` is now also asked of `apart`, so for errorless stops the `cell_region_near_gap` row records a margin that is not a stop's own distance. Remember it when reading K telemetry.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 only as far as the deviations below. Q8 for the two main files only. The first two matter most.
- **Unnamed pairs of lengths** (sure). `(holding, apart)`, `(within, apart)` and `reach: (f64, f64)` pass through `Regions::free`, `RegionAsk::Free`, `RegionMemo::free`, `near_is_free` and `clears_every_stop`. The first two pairs differ in meaning, both are metres, and a swap compiles. `clearance.rs:410`, `:5680`, `cell_region.rs:936-975`.
- **Which distance belongs to which set is held by convention** (sure). `of_the_part` (`part_distance.rs:591`) restates the condition of the `match` that chose the set a few lines earlier. The two must agree for soundness, and nothing ties them.
- **`near_piece` has a copy** (sure). `within_by_surface` (`part_distance.rs:1720`) builds the same `NearPiece` inline. Probably one of several in that file.
- **Three near-identical memo doors** (likely). `RegionMemo::free`, `side` and `near` repeat the posed test, the `Whole` arm and the lifted-boundary entry. `near` is now `free` then `side`, but is written apart. Its only caller outside tests is the not-yet-wired head reading.
- **`side_of_station` only calls `witness`** (likely), same arguments, second doc.
- **`feet_rows::read` copies the caller's trim loop** (sure), with a literal 1024 for `RUN_CUTS / 4` (`feet_rows.rs:101`). This is how M5 stays hidden.
- **`Option<Option<_>>` twice, each with a lint exception** (likely). A small enum would say it.
- **The doc of `by_feet` is longer than the function** (likely), and its measured counts have nothing that re-takes them. M1 is what that led to.
- **The closed row still reads as a plan** (likely): "To be its own unit, after the rest ask is wired".

## Spec deviations
- Reported by the author: the hand-ons (spline carriers, unplaced stations, spline edges over a plane) and the two guards no row distinguishes.
- Not reported: the hand-on beside a curved trim at thousands of bands (M1), the extra time on many-stop faces (M2), and the missing row for the second set (M4).

## Rubric
- **Idiom and structure: 4.** One reading replaces two and the clearing step is shared; the bare length pairs cost it a point.
- **Test quality: 3.** Clear and near-miss pairs with closed-form distances are strong; M3 to M5 are real holes.
- **Doc and comment honesty: 3.** The soundness argument is careful and I could not break it; the cost claims do not hold.

## Executed, and only read
- **Executed:** the fuzz, cost and gap rows; 21 mutants over the part-distance, cell-region and stratum rows; 7 of them over 33 body and rest rows (about 25 to 35 s a pass), and main's readings over the same 33, all green; `feet_rows` at ε 1e-6 and 1e-12; the old/new check of claim 10; `work.py lint`, ok.
- **Not finished:** four body rows passed my 25 s cap, and eight more were never timed: `a_cap_past_the_band…`, `the_cap_scan_clears…`, `a_notched_tongue_refuses…` and `a_part_within_the_band…` are the four. No verdict from me on any of the twelve.
- **Not run:** anything in sweep, the tour, the slow sets whole. I did not re-take the PR's side-by-side table or its 10.8 s / 23.7 s. My times are from a shared 4-core box with other runs going, so read them as rough.
- **Only read:** windows through a motion, `Region::Whole`, spindle and spline carriers.
- **Wall clock:** about 1 hour.
