a torus face that is the rest round one patch

**Yes, there is a third cause. The door reads the rest exactly as it reads its hole, so it gives wrong `Empty` and also wrong `PositiveArea`. No finished body reaches it that I could find: `finish` refuses such a face, for a wrong reason.** On the way I found a much more ordinary body for the cause you are mending (section 4).

Head of my rows: `scalar/review-loop-that-winds` at `ac8d07bb286`, built on the frozen head `ec9d4ffbad2` with my instrumentation. Your mend is not in it.

## 1. The doors · DEMONSTRATED · sure

Random patches with four arc sides; the rest and the patch are the two faces of one torus. Two bodies, `chart_region_overlap`, seed `0xe23d89bffe0f33ec`. "Clear" keeps every patch off the chart's cut at 0; "anywhere" does not.

| the rest against a patch that is | truth | clear: `Empty` | clear: `PositiveArea` | anywhere: `Empty` | anywhere: `PositiveArea` |
| --- | --- | --- | --- | --- | --- |
| elsewhere on the torus | share | **178 of 178** | 0 | **167 of 167** | 0 |
| inside the hole | apart | 2 | **200 of 202** | 13 | **188 of 201** |
| across the hole's edge | share | **41 of 220** | 179 | **50 of 232** | 182 |

- **In all 1200 pairs the rest gives the same answer as the hole's own patch.** The 179 and 182 right answers in the last row are that luck. Part of the `Empty` in the last two rows is the branch cause, since the hole's patch reads `Empty` there too.
- These are the first wrong `PositiveArea` I have seen from this door.
- Swapping the two faces changes nothing. Two rests against each other, which always share, read as their two holes do.
- One body, both faces on one record (300 pairs): the same. Elsewhere 90 of 90 `Empty`; inside 93 of 100 `PositiveArea`.
- Cause, by inspection: `ScaledFace::build` reverses a clockwise outer polygon (`chart_region.rs:3541`), as you say.

Reproduce: `rest_of_a_torus::c_the_rest_against_patches`.

## 2. What a finished body gets: none does finish · DEMONSTRATED · sure

- I built the notched donut by hand: two meridian planes and a third across, its torus face's one loop being the notch's rim. **`finish` refuses it with one finding, `CurvedSenseInverted` on the torus face.** I believe the body is sound, so check 6 makes the door's mistake too: it reads the loop as the side of its disc.
- With that face's sense turned the wrong way, check 6 passes it and check 7 refuses the body (`NegativeVolume`). Neither form finishes.
- The same finding on the rest in 120 of 120 random four-sided holes and 60 of 60 L-shaped ones.
- So the census never asks the door about such a face. On the hand-built body the door does answer `Empty` for a pad elsewhere and `PositiveArea` for one inside the notch.
- **If check 6 is mended first, this door goes live.** The two should land together, or the door first.
- A rest round a spiric oval, which your other lane built, I did not build. The door refuses spiric edges with `NonPlanarTrim` (seen on pads), so I expect it to refuse there (`likely`).

Reproduce: `c2_`, `c4_`, `c5_`.

## 3. Who hands out such a face today

- **Booleans: none seen.** 2426 torus faces from a one-face and a two-face donut: 555 random sector notches (subtract, intersect, unite), 20 boxes and 12 slabs (subtract only). No outer loop bounds the rest. A notch clear of the seams is a **ring** of a face that keeps its seams. Boxes and slabs are few because each cut is slow, and balls were not run.
- **STEP importer: refuses, by inspection, not run.** `crates/step-import/src/entities.rs` refuses a torus face whose one seamless bound leaves the face outside it ("goes round the torus both ways"). `a_torus_bounded_by_rings_alone_refuses_for_its_seams` pins it on a donut less a pocket. I did not build that crate.
- **`finish`: refuses,** section 2.

On that, the third cause is not P0 today by any route I tried. The refusal of a sound body by check 6 is live for whoever builds one by hand.

A spline chart closed both ways: none at hand, not tried.

## 4. The branch cause on an ordinary donut · DEMONSTRATED · sure

This is finding 1 again, in the tube channel, and it is worth a row in your mend. A donut revolved from one full circle is one torus face. I set a pad (a sector block less the donut) on its top at 24 places round it.

- **All 24 read `Empty`.** The donut's face is lifted to `v` in (−6.28, 0) and the pad's to (0.64, 2.50).
- With a notch cut by `subtract`, the donut is still finished, and all 20 pads clear of the notch read `Empty`. **`finish` refuses the true record of each as `StaleContactDeclaration`.** On the whole donut the true record finishes, all 24 times, though the door says `Empty`. I do not know why.
- A donut of two faces: 21 of 24 read `PositiveArea`, and 3 read `Empty` on both faces.
- After the mend, look at the ringed face too. On the notched two-face donut, 17 pads that share read `Escalated`. That is a refusal and not a wrong answer, but it means the ring leaves such a face unread.

Reproduce: `c7_the_cut_donut_against_pads_all_round`.

I have nothing running, and I am ready for the new head.
