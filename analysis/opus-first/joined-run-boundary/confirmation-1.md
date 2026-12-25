# Confirmation of the second fix pass, PR 10816 at `d351fb5534d`

**NOT CONFIRMED.** Finding 1 itself is repaired: none of my 15 lost operations is lost any more, and no volume is wrong. But the repair and `misses` each bring a new fault that main `9b37f8498b` does not have, and a debug print is committed.

**What has to change**
- **A. MAJOR.** `Beside::misses` calls a side missed that the run crosses. The reading then answers `NoInterior`, silently. Main refuses (item 3).
- **B. MAJOR.** The gate confirms an edge-in-face record for an edge that pierces the face, and finishes the body. Main refuses the record as stale (item 2).
- **C.** `eprintln!("DBG settle …")` at `crates/topo/src/boolean/reduce.rs:2349-2354`, from `2f15f83ff`.

Rows for A and B are on `splice/review2-10816-confirm-rows` (`eee40eed4`), in `planar_lane_rows.rs`. Both are red on the untouched frozen head and green on main, at ε 1e-6, 1e-9 and 1.37e-12. The probes are in `analysis/splice/joined-run-battery/review2/`.

## 1. The bars: repaired, with a few stray losses

40,328 operations at each ε, against main, volumes by clipping:

| ε | right on both | gained | lost | wrong |
|---|---|---|---|---|
| 1e-6 | 3,968 | 943 | 0 | 0 |
| 1e-9 | 4,471 | 1,222 | 1 | 0 |
| 1.37e-12 | 4,468 | 1,220 | 3 | 0 |

- **Sets:** your `bars.rs` at seeds 3, 21 and 22 (near 60) and 31 (near 15), 5,000 operations each. Then five families of mine, 800 poses each: a wedge's corner, a thin wall, a notch, a slot inside the face, two notches. The first three also with the bar as cubics, 400 poses each. In mine the ridge starts 0.15 to 0.97 zero bands off the plane, and either end of it is the one in band.
- **My original set** (seed 3, near 60, ε 1e-9): 59 gained, 0 lost.
- **The lost ones are three poses:**
  - `RV_FAM=4 RV_SEED=5`, pose 440, `A∩B`, at 1e-9 and 1.37e-12: `CarryRefused { Found, Unread }` on an edge and a face. The census reading under it is in band at 8.6ε (`ContainRead::Edge`). It did not come from `run_in_plane_face`, so it probably came from the branch for an edge wholly on the plane, which still places a piece by its middle alone (`ef_overlap_cells`); that part is by inspection.
  - `RV_FAM=2 RV_SEED=5`, pose 401, `B∖A`, at 1.37e-12: `Crossing(OnEdge)`, margin 4.9ε.
  - `BARS_SEED=31 BARS_NEAR=15`, bar 1233, `B∖A`, at 1.37e-12: `Crossing(OnEdge)`, margin 9.76ε. This is in your own family, where the PR's table has no loss.
- **Note:** at 1e-9, 27 operations that main refused as `CurvedPierceUnsupported` now refuse as `ClassificationInvariant`: 24 "two crossing germs of a vertex pair lie along one direction", 3 "odd number of surviving crossing records". The PR body discloses only the "germ record without a clean" fault. I did not check whether they need this change.

## 2. `on_plane`: broken, by a simpler route than the two you named

`run_in_plane_face` asks only for a run in the face. It does not ask what the edge does past it.
- **Pose:** a bar grafted beside a brick, with a caller's record (`Built::recording`) that its ridge lies in the brick's top.
- **Both ends off the plane, piercing the face at a sine of 1e-2 or 0.1:** the record confirms and `finish` returns a finished body, with one solid up to 2 cm inside the other. The same for a ridge that starts on the face and dives in, up to a sine of 0.15. From 0.17 it refuses in band. Main says stale to all of them. Same at the three ε.
- **"Any but a slight angle" is not so:** the run is about 2ε over the sine, so up to about 0.16 rad (9°) it is long enough.
- **What limits it:** the full census still reports the pierce; the record removes no finding there. A body handed over with no record at all is finished on main too. So what is lost is the gate's refusal of a false record. The carry asks the same confirmation where records land (`records.rs`, `confirm.meets`), so a record can also land on an edge that only passes through. I built no body where that happens.
- **Two runs with differing sides:** only the first run's sides are read (I saw its witness alone). With plane, cylinder and cone walls the sides cannot differ along a line. With a turning spline wall they can, but in my pose the kernel could not read that wall at all and refused. So I have no false record by this route, and no proof that there is none.
- **Notch and thin walls:** a run about a notch, and walls 12, 19 and 30ε thick, confirm. A bar hanging into the material is still caught as `TouchInterference`. A run wholly over a notch, and one along the face's side, refuse in band where main says stale: loud, and no worse.

## 3. `Beside::misses`: broken

`leaves` halves from the far end towards the span's end and stops at the first point not decided clear. If the run left the side and came back, that point is the return crossing. Everything nearer the end is taken as the end's own, so the side is "missed", its open window is dropped, and `search` is not run.
- **Pose:** a cubic starts 0.4ε beside a side, goes 29ε from it, comes back over it 10⁴ε along at a sine of 1e-2, and crosses the plane 10³ε later. Head: `NoInterior`. Main: a typed refusal.
- **Rate:** 10 of 2,570 clear poses at 1e-9, 2 of 321 at 1e-6, 1 of 449 at 1.37e-12. I put the ten at 1e-9 to main and to the head with `misses` switched off: both refuse all ten.
- I read one face only. I did not build a body with such an edge, so I can't say whether a wrong body follows.

## 4. My earlier findings

My report had eight findings, not nine.
- **2** (no body needs the split): mended, with a row.
- **3** (`unread_to` over-refuses): mended. 6 of 1,067 clear cubic poses refuse, from 74. With `misses` off it is 73, so that gain rests on the reader that item 3 breaks.
- **4** (two parts held by no row): half mended. Taking out the refusal of an unread stretch now turns `a_side_met_as_the_line_leaves_the_surface_refuses` red. Taking out `cut.search` still turns nothing red in the end-rule, face-reading and planar-lane rows, at any of the three ε.
- **5** (the reason for the lost seam operation): not mended. The body still says that of the operations measured only that one rests on counting a place within the band of the root. With a strict order it still refuses, at the same margin (−4.0ε). And `a_bar_whose_ridge_passes_a_wedges_corner_in_band_builds` goes red with a strict order, so something else does rest on it.
- **6** (an unread stretch dropped once a place is found): mended.
- **7** (the straddle arm taking a boundary split): mended, by inspection; the arm now asks `crossed != 0`.
- **8** (one in-band place refuses the whole reading): mended, by inspection; a farther one is set aside.
- **Style 1** (`several` has no reader): stands. **Style 2** (`OnSpan::Joined`'s doc): mended.

## 5. `TrimWhy::End`: I found no wrong vertex

The end is the one the run is read from, and its own point is what is asked. In my five families at 1e-9, every end refusal that names the bar's ridge names the end that is in band, whichever way the bar was built. Switching the arm off turns its row red. One limit, by inspection: the member left open need not be the side the end is in the gap of, so moving that end may uncover a second refusal.

## What I ran
- **Ran:** the above at ε 1e-6, 1e-9 and 1.37e-12 unless one is named, in builds of the head and of main; the mutants against 75 committed rows at 1e-9; the seam battery at 1e-9 on the head, with and without the strict order. The counts and mutants come from a head build with the debug print removed and my switches added; the two rows ran on the frozen head as it is.
- **Did not run:** the full suites, the slow set, `clippy`, the rim battery, `Interval` or `Dual64`.
- 118 of my poses at each ε failed in their own fixture (a slot narrower than the band allows) and are not counted.

Started 09:10 UTC, ended 10:26 UTC, 2026-12-25. Tokens, summed from my own transcript up to just before this message: 65,329 output, 316,800 cache writes, 12,084,741 cache reads, 78 uncached input. Nothing was posted on GitHub but the branch.
