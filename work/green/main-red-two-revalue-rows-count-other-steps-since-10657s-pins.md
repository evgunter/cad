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

## Moved again, and a third row (2026-12-25)

On main `da1eed6f35`, at the default ε, each row run there by itself (ATTEMPTS,
while checking PR 11050, whose tree reads the same numbers):

| row | pinned | read |
|---|---|---|
| `revalue_boss_union_apart_to_its_parting` | [2524, 3926, 2970, 3915] | [2524, 3924, 2982, 3969] |
| `revalue_plate_param_apart_to_its_parting` | [3986, 7298, 2522, 2477] | [3986, 7290, 2550, 2580] |
| `revalue_cut_cylinder`, steps unread under `SideAtInfinityRead::Side` | 10 | 8 |

So `boss_union` now moves in its checks and its steps before the parting too,
and `plate_param` is red as well. Which merge moved them is not bisected. None
is laundered and none has drifted.
