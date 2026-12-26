**No. No scene I ran builds in silence with added material overlapping another piece. That covers 1,636 scenes on 11308's new head merged with 11151.** Neither PR is at fault in anything I found.

# 11308 at `118b0339d` merged with 11151 at `fbecaccb7a`

- **Merge:** `afd6823acebab9aec96198494414def4ed3eca8e`, a throwaway that was never pushed. It merged without conflicts.
- **The `SideNear` arm is still needed.** Without it the merge does not compile: the `match` in `runs` (`crates/sweep/src/blend/reach/beside.rs:291`) does not cover `Bound::SideNear`. Whichever PR lands second has to add it.
- **"Main" below** is `a76b68e92`, the same commit as last time. All scenes are blends of size 0.1 at f64.

## Counts
Truth is the volume the piece shares with the filled host, less what it shared before, or else a sampled point of the fill in it.

| Scenes | Run | True overlap, said for certain | No overlap, nothing said | **Silent** | Refused |
|---|---|---|---|---|---|
| Outside-corner blocks, all 432 this time | 432 | 432 | 0 | **0** | 0 |
| Small cubes | 508 | 508 | 0 | **0** | 0 |
| New, aimed at the narrowing | 696 | 608 | 88 | **0** | 0 |
| **Total** | **1,636** | **1,548** | **88** | **0** | **0** |

Your 827 were 319 blocks and the 508 cubes, because last time's block run was cut short. This run covers all 432.

- **Nothing is said undecided, and no certain finding is false.**
- **Two of the 1,548 are confirmed by hand.** The Boolean gave no volume for them, and no sample point fell inside. Both are the same block at a 60° corner, filleted. By the geometry its flank dips about 1e-6 into the fill.

**What main does with the same scenes**

| | Main refuses | Main builds, and has no such finding |
|---|---|---|
| True overlap (1,548) | 1,218 | 330 |
| No overlap (88) | 14 | 74 |

- The 43 scenes from last time, where main refused and 11151 alone was silent, are among the 432. All are now said for certain.
- Main refuses 14 pieces that are clear of the fill. The merge builds them and says nothing, which is right.

## The new scenes
Each host was run with both verbs.

| Host | Corners | Run |
|---|---|---|
| Boss in the plate's corner, its base edges meeting there | 60, 120, 150° | 96 |
| Free-standing boss, whole foot | 60, 120° | 64 |
| Pocket floor, two edges | 60, 120, 150° | 96 |
| Pocket floor, whole rim | 60, 90, 120, 150° | 160 |
| Boss with a corner cut into it, whole foot | 60, 90, 120, 150° | 160 |
| Boss with walls leaning alike, 0.2 in, 0.2 out, and upright | 90° | 120 |

The two pocket hosts and the cut-in boss are where the band's own corner points out, so they exercise the short window and the mitre's plane.

The blocks were 0.01 and 0.2 to 0.3 wide, placed:
- 0.0005 and 0.004 to each side of the mitre's plane;
- 0.0005 and 0.004 short of the edge's end and past it;
- at 97% and 102% of the way to the fill's outermost point (not on the first run's hosts).

## What I did not run
- **Unequal sizes on the two bands:** the request takes one size for all its edges.
- **Bosses whose walls lean unequally** (0.2 and 0, 0 and -0.2, 0.2 and -0.1). They refuse on their own, `UnbuiltEnd(FootInsideAFace)`, before any other piece matters. This is the case that `turn_reach`'s doc says it leaves out, so nothing here tests it.
- **A free-standing boss at 150°.** It refused both times on its own. 150° is covered by the other plan-angle hosts.
- **416 aimed scenes were never tested**, because their host did not build alone. They are not in the counts. Most were rims that I first asked for only in part, and I ran those hosts again with the whole rim.
- Interval, documents, other values of ε, round sides next to a corner, and sizes near where a face closes.
- 11308's own suites and its refusals within one solid.

## Usage
- **Elapsed:** 05:58 to 07:36 UTC, about 1 h 38 min. Roughly an hour of that was waiting for the build slot.
- **Builds:** five runs of the build script that got the slot, one of them failing for the missing arm. Two cargo jobs at a time.
- **Tokens:** I cannot see my own token count.

## State left behind
- Nothing was committed or pushed. `bypiece/review-11151-c9f27` is still at `c603ce618`.
- The scratch worktrees and the target directory are deleted.
- In `/root/.local/share/cad-work/rev-11151-c/notes`:
  - `scenes.txt` and `scenes2.txt` hold every scene with its coordinates;
  - `x308_1.log`, `xbase_1.log`, `x308.log` and `xbase.log` hold the answers;
  - `hosts.rs`, `fuzz-delta2.rs`, `rb-root.rs` and `scratch-11308.patch` rebuild the run.

