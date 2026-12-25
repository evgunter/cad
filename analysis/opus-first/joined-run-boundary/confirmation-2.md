# Narrow confirmation, PR 10816 at `741e7e6c0`, against its merge base `7f737785e`

**NOT CONFIRMED, on B alone.** A and C hold.

- **B1. MAJOR:** an edge that dives into a face near its side is still confirmed as lying in that face, and the body is finished.
- **B2. MAJOR:** the new `dives_in` calls a true record stale, and a union that main builds is lost.

Both have one cause. Rows for them are on `splice/review2-10816-narrow-rows` (`10bcea660`), in `planar_lane_rows.rs`.

## B. Broken, both ways

**The cause.** `dives_in` judges a cell between two cuts, and `cell_held` places that cell by its middle. That is sound while the edge is on the plane, because the face's boundary then cuts it. Once the edge is far beneath the plane, no boundary edge meets it, so there is no cut where it passes under a side. The cell then runs on past the side, and its middle says nothing about where it went in.

**B1. False records still confirmed.** The ridge goes in through a brick's top a little inside a side and comes out through that side, so its middle is past the side.
- **Pose in the row:** it starts 0.5ε over the top, 0.1 m inside the side, at a sine of 0.1, 0.4 m long. The record confirms and `finish` returns a finished body, with one solid through the other.
- **Of 18 such poses** (sines 1e-3, 1e-2 and 0.1; 0.02, 0.1 or 0.19 m short of the side; starting on the face, or both ends off it), 15 are finished, at each of the three ε. The other 3 have their middle over the face, and are refused.
- **Red on the head at the three ε, green on main at the three ε.**
- The old poses are repaired: every dive and pierce with its middle over the face is now stale, and your copy of my row is green.
- The limit is as before: this is the gate's refusal of a caller's record. I found no operation of the kernel's own that writes such a record.

**B2. A true record called stale.** A plate 2 mm thick has two arms. A thin bar's ridge rests on the near arm for 20ε, leaves over its side at a sine of 0.05, and passes under the far arm without touching it. The cell from the near arm's side to the ridge's end starts on the plane, ends beneath it, and has its middle under the far arm, so it counts as a dive.
- `bar ∪ plate` refuses as `ResultInvalid { StaleContactDeclaration { EdgeFace } }`, the same words as my first finding.
- **At 1e-9** main builds it with the right volume: 2 of 234 operations in this family are lost.
- **At 1.37e-12** the same 2 refuse, where main refuses in band, so that is no loss against main. With `dives_in` switched off the head builds them.
- **At 1e-6** none is lost; both refuse in band.
- With the far arm taken away, the same unions build.

**What would meet both, as a suggestion only:** ask where the edge goes just past the run that the plane holds, and not over a whole cell: whether, where it leaves the band beneath the plane, its point is still over the face.

**Other true records** are kept: a ridge that lifts off over the face, and one that leaves over a side 12 to 60ε on, at sines from 1e-3 to 0.05. One of those nine refuses in band, 2.1ε beneath the side, where main says stale.

## A. Held
- **Old poses:** 2,570 clear at 1e-9, 321 at 1e-6, 449 at 1.37e-12. None reads `NoInterior`. 32, 6 and 9 of them now meet the side; main refuses every one of these poses. Your copy of my row is green at the three ε.
- **New family:** runs that come back once, twice or three times, that touch the side and turn, that graze it, and that stay near it. I asked `on_the_run` directly with the root known, since `cross` refuses most such curves first.

| ε | runs that return or touch | passed as apart | the same with the old `misses` put back |
|---|---|---|---|
| 1e-9 | 1,212 | 0 | 520 of 1,501 |
| 1e-6 | 1,208 | 0 | 570 of 1,569 |
| 1.37e-12 | 1,346 | 0 | 632 of 1,804 |

- The two columns differ in number because each run stopped at 80 seconds. No run was met at a wrong place.
- **Within the end's own stretch:** a run that starts in band of the side and moves steadily away reads as the end's, as a straight line on the same path does.
- **NOTE:** runs that stay near the side, or graze it without meeting it, now mostly refuse in band. The last head passed them. That is loud.

## C. Held
- **Bars** against main, 25,616 operations at each ε (your set at seed 3 near 60 and seed 31 near 15, and my five families):

| ε | right on both | gained | lost | wrong |
|---|---|---|---|---|
| 1e-6 | 2,359 | 715 | 0 | 0 |
| 1e-9 | 2,759 | 955 | 0 | 0 |
| 1.37e-12 | 2,759 | 955 | 0 | 0 |

- **The three stray losses** are gone at every ε where they appeared.
- **The census's placing of a piece** by `cell_held` in both passes: no loss and no wrong volume in the bars. Its use inside `dives_in` is B.
- **`cut.search`** has its row: taking it out turns `a_side_the_pass_leaves_open_is_met_by_a_joined_run` red at 1e-9 and 1.37e-12. I did not try it at 1e-6.

## What I ran
Builds of this head and of its merge base. The counts come from a head build with my switches added; the four rows ran on both trees as they are, with only the row file replaced. I did not run full suites, the slow set, `clippy`, cubic bars, or the rim and seam batteries.

Started 13:49 UTC, ended 15:05 UTC, 2026-12-25. Tokens, from my own transcript up to just before this message: 35,055 output, 409,046 cache writes, 8,809,135 cache reads, 39 uncached input. Nothing was posted on GitHub but the branch.
