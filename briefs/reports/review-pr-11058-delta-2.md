Parts 2 and 3, and `c_`, on PR 11058

**The mended gate holds: I could not break it. Four things are still owed: a red row, a false piece of advice, two lines of the PR body, and the `c_` cause, which this gate does not close.**

Part 1's tables ran on `175d14e5763`. The author's rows below ran on `76bf62ed3f7`, which changes only test files and a comment. My rows: `scalar/review-loop-that-winds` at `a427dc73005`.

## What is owed

**1. MAJOR for the PR, not the door · DEMONSTRATED · sure. The new donut row is red.** `a_true_record_of_a_pad_on_a_notched_donut_is_unread_and_not_stale` expects `SeamBranch` and gets `Ok(PositiveArea)`, which is the right answer: in that pose donut and pad are drawn on one branch.
- **What to use instead:** the notch over x < 0, y > 0 (their z range), with their pad where it is. It reads `SeamBranch` now, and a wrong `Empty` with the tube channel taken out of the gate.
- **Avoid** a pad over x > 0, y < 0, or the notch there. Those refuse by the other channel, so the row would not hold the tube's.
- I ran all 24 poses at the door only, not through `finish` (`c9_`).
- The two cone rows I reported red in part 1 are mended and pass. So do the other two rows in the file.

**2. MINOR · DEMONSTRATED for the refusals, BY-INSPECTION for the text · sure. The advice for `SeamBranch` is wrong on a torus.** `validate.rs:5263` says to "turn one part a little about its axis, so the seam falls away from the contact". A pad on a one-face donut refuses at all 24 azimuths I tried, because the two differ in the tube's angle, which that turn does not move. The mend brings this advice to a torus for the first time.

**3. MINOR · sure. The PR body is behind the change.**
- It does not mention the seam gate.
- It says no true `PositiveArea` is known to be lost. My finding 5 has 16 pairs on the drum and 20 on the cone band.

## 2. The gate's claims

| claim | verdict |
| --- | --- |
| every channel that a chart closes in is asked | **held.** Unit row red under each of six mutants: torus tube, cone, sphere, spindle and net called open, and a sphere's latitude called closed |
| a spline is closed unless decided open | **held on a hand-made net; not reached on a body** |
| excess metred by the greatest arm over the pair's window | **held.** Both unit rows red with the least arm |
| inside one window only the ends are one point | **held, by inspection.** I found no counterexample on any kind |

**On the closed spline wall:**
- Whole bodies cut at generators refuse before the gate (`ChartDivergence`, `NonPlanarTrim`), 25 of 25.
- I tried to put two walls made only of iso lines on one record. The kernel refuses that in 72 of 72 poses (`DescriptionUncertified`, `Unimplemented`).
- The table with many trims hit its 580 s limit with no result.
- One gap, by inspection, `speculative`: the lift asks `spline_net_closes` and the gate asks `spline_net_opens`. At one band they cannot both be true. A net minted at a coarse band and asked at a finer one could be both, and the gate would then not ask that channel.

## 3. My earlier findings

| finding | state |
| --- | --- |
| 1, the seam gate | taken |
| 2, `ShortLoop` text and row | taken, and the lune from pole to pole is a fair new name for what is left. **Half:** no text I read says the wrap went from an abort to a limit, so `ends_the_question` no longer stops there |
| 3, surviving mutants | taken. "Only a cylinder" now reds the cone row and the level-rim row. I did not rerun the check-order mutant |
| 4, the silent reader | taken |
| 5, right answers lost | **not taken**, see 3 above |
| 6, the `offc_r1` repair | taken, named in the body |
| S1, S3, S4 | taken |

## `c_`: not closed by this gate · DEMONSTRATED · sure

Two bodies, seed `0xb093c854207ab677`, both kinds of placement together:

| the rest against a patch that is | truth | `Empty` | `PositiveArea` | `SeamBranch` |
| --- | --- | --- | --- | --- |
| elsewhere | share | **338** | 0 | 17 |
| inside the hole | apart | 0 | **378** | 24 |
| across the edge | share | 0 | 371 | 72 |

The rest still reads as its hole does in 1200 of 1200. The wrong `Empty` across the edge is gone, so that part was the branch cause. The hand-built notched donut is still refused by check 6 (`CurvedSenseInverted`), and that refusal is still what keeps the door from being asked.

## A correction to my last message

I said the true record on the **whole** one-face donut finishes although the door says `Empty`. **That was my error:** my lookup named the wrong face. With the right face it was refused as `StaleContactDeclaration` with the tube channel out of the gate, and refuses as `CensusUnsupported` with it in (one pose, `c8_`). So the whole donut was a wrong refusal too, like the notched one.

## An everyday pose among the apart pairs

A pad inside the notch of a one-face donut shares nothing with the tube face. It read `Empty`, rightly, and now refuses as `SeamBranch`, 3 of 3.

## Not run

The slow and fast sets, clippy and the gates, the interval scalar, and STEP import. The mutants were a temporary switch that I took out again, so they cannot be rerun from my branch. I have nothing running.
