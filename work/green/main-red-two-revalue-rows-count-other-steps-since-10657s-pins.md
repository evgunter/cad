---
id: main-red-two-revalue-rows-count-other-steps-since-10657s-pins
kind: issue
title: Main red: revalue_corpus counts ten more steps past boss_union's parting and two fewer unread on cut_cylinder
status: open
opened: 2026-12-25
---

**What happens.** Two slow rows of `editor-core`'s `revalue_corpus` read off
their pins at the default ε:

| row | count | pinned | read |
|---|---|---|---|
| `revalue_boss_union_apart_to_its_parting` | steps past the parting (the last of its four) | 3915 | 3925 |
| `revalue_cut_cylinder` | steps unread under `topo::SideAtInfinityRead::Side` | 10 | 8 |

The other three counts of the first row, and the 46 opaque steps of the
second, are as pinned. In both, nothing is laundered, no decision is answered
with another sign, no re-valued margin has drifted and no decision escalated.
The other two ε rows were not run.

**Since when.** The counts are already 3925 and 8 on `ffc5ed4fc12`
(2026-12-25 04:52Z), and on `4ba46f61e5c` by PR 10940's lane.

- **Not PR 10933**, which merged onto `ffc5ed4fc12`: every step of both builds,
  with its question, predicate, sign and margin, is the same there and at
  `fb5af61eaf3`, which holds
  it, in both documents.
- 3915 is written by PR 10657 (`8715ac1df2c`), whose branch had last taken main
  at `02968f610bd` (01:29Z) when it did. So the move is by a merge between
  `02968f610bd` and `ffc5ed4fc12`, or by two of them together. About forty touch
  `crates/`. The 10 of `cut_cylinder` is older (`a04d913923a`), and PR 10657
  kept it. Bisected below.

**To settle it.** Find the merge, and compare the steps on its two sides: the
rows print totals, and a step more unread is where a laundering would show
(`hold_left`'s message). Only then move a pin, with that sentence beside it.
The same row pairs its checks to another count at each ε
(`work/green/boss-unions-checks-pair-to-another-count-at-each-eps.md`), so the
choice asked for there is asked here too: whether an exact count that moves
with merges that touch neither document is the right pin.

`RUST_MIN_STACK=8388608 cargo nextest run --profile ci -p editor-core --ignore-default-filter -E 'test(=revalue_corpus::revalue_boss_union_apart_to_its_parting) + test(=revalue_corpus::revalue_cut_cylinder)'`

## Bisected (2026-12-25): PR 10902

Both rows pass on every merge tried up to `bdf3800aa91` (PR 10857), PR 10657's
own among them, and both fail, on the readings above, at `ffa9908e8bf`: PR
10902, SECT's ("A path past a curved face's edges crosses only those it is not
shown clear of"). It changes which edges a region walk crosses, so other steps
in these two counts are to be expected. Whether a step went unread that should
be read is what the pins ask, and it is not looked into. One ε, the default.

The row is SECT's to settle: compare the steps on the two sides of the merge,
then set the pins with that sentence. The other two `revalue` rows that
`main-red-three-tilted-cut-rows-and-two-revalue-rows-moved-on-12-24` names were
pinned again since, and this is the later move of one of them.

## `boss_union` no longer parts, since PR 10503 (2026-12-25, SCALAR)

Bisected over main's first-parent merges, `-p editor-core`, the default ε. The
counts are [choices in step before the parting, checks paired, steps before it,
steps past it]:

| main at | `revalue_boss_union` | `…_apart_to_its_parting` | `revalue_plate_param_apart_to_its_parting` |
|---|---|---|---|
| `aff0a06fae8` (PR 11028) | green | [2524, 3926, 2982, 3940] | [3986, 7298, 2546, 2507] |
| `dc204bac288` (PR 11011) | green | [2524, 3924, 2982, 3969] | [3986, 7290, 2550, 2580] |
| `2453a5c3d31` (PR 11082) | green | the same | the same |
| `a2fb4141477` (**PR 10503**, the next) | red: it compares under `Apart` | [6058, 3924, 7000, 0] | the same |
| `63afd60f145` (PR 11044) | red, the same | [6058, 3888, 7113, 0] | [3986, 7098, 2838, 2868] |

**What PR 10503 did is the better answer.** The two builds of the apart move
now run in step to their end: 6,058 choices compared where 2,524 were, no step
past a parting, and none laundered, drifted, escalated or turned. (By that PR's
rule a pair of faces read clear leaves nothing on the record, so they would have
parted at such a pair. That is by reading. The step that they parted at was not
looked at.) So `revalue_boss_union` is to be pinned under
`Move::Apart`, and the row that holds the document up to its parting has no
parting left to hold.

**The counts move at other merges too**, by tens: twice in the table above, not
bisected. The pins of both rows that were taken in PR 11024 are from a branch
and not from any main in the table. Not run at main's tip, nor at another ε.

ATTEMPTS has the note on its log. It re-pins them on main's tip, at the three ε.

**Claimed by ATTEMPTS, 2026-12-25**: PR 10503's lane takes the pins again at
main's tip, at the three ε, and settles what becomes of the row whose document
no longer parts.

2026-12-25 (LATHE): the counts moved again after 63afd60f145. At c1fc8c4d34, 5d48996db2 and b0cdf9520a alike: `boss_union` apart [6014, 3888, 4827, 0], `plate_param` apart [3898, 7098, 2174, 2116]. So the move is between 63afd60f145 and c1fc8c4d34, not bisected. `cut_cylinder` there reads F54 `opaque: 72` where 308 is pinned, beside the 8 unread that this row has.

2026-12-25 (SCALAR): the counts moved again between b0cdf9520a and 40be0580752: `boss_union` apart [6014, 3888, 4935, 0], `plate_param` apart [3898, 7098, 2278, 2226]. The first two of each stand; the steps before and past the parting moved. Not bisected; PRs 11127 and 11126 are both between the two, so the move may be SCALAR's. At 40be0580752 nothing is laundered, drifted or escalated. Pins are best taken at a tip that has both.

2026-12-26 (SCALAR, PR 11204's lane), at 3feec251549 and 52e0efbb362 alike, the default ε. Two more rows of `revalue_corpus` are red, which no row named:

- **`revalue_heat_sink_fins`**: 21 steps unread under `topo::ShellWitnessRead::Side`, where 21 are pinned under `topo::SolidPointRead::Read`. PR 11155 (BOXFINISH) brings `ShellWitnessRead` in, so by reading they are the same steps under their new name, and the pin is to be re-spelled.
- **`revalue_loft_prism`**: pinned as comparing under `Move::InStep` alone, it now runs in step to its end under `Move::Apart` (1,281 choices compared, none laundered or drifted). Six `topo::CensusRead::EdgesParallel` turn from exactly 0 to between 2.0e-8 and 1.5e-7, and the row owes none by its pin. `boss_union` changed the same way at PR 10503, so that PR is the first to look at. Whether the six are owed is the question that `work/inlane/under-the-apart-move-heat-sink-fins-parts-at-a-point-exactly-on-a-plane.md` asks.

The counts of the others moved again: `boss_union` 6,020 choices compared and 3,864 checks paired; `plate_param` apart [3898, 6970, 2338, 2286]. Nothing in any of them is laundered, drifted or escalated.

2026-12-26 (RESTFRONT, PR 10868): that PR moves the counts again, for one
reason, so whoever takes the pins at a tip that holds it finds the lower
figures. The certificate of an edge known in advance no longer asks how its two
faces meet, so its seven `WedgeRead::Arm`, seven `WedgeRead::Wedge`, one
`ContactRead::Touch` and the crossing readings leave, for 54 edges as checks
and 57 as choices on `plate_param`, and 24 and 12 on `boss_union`. On main at
eb532a52f4a and on the PR's head over ab208ab0742, the default ε:

| | main | the PR |
|---|---|---|
| `plate_param` apart | [3898, 6970, 2338, 2286] | [3486, 6106, 2234, 2200] |
| `boss_union` apart | [6020, 3864, 4936, 0] | [5951, 3480, 4873, 0] |
| margins moved, `plate_param` apart | 2743 | 2215 |
| margins moved, `boss_union` | 4159 | 4003 |

The PR's counts are the same at 1e-6 and 1.37e-12, where the moved margins are
2199 and 2206 on `plate_param`, and 4004 and 4041 on `boss_union`. Nothing in
either is laundered, drifted or escalated.
