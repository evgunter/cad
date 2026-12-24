---
id: boss-unions-checks-pair-to-another-count-at-each-eps
kind: issue
title: Main red: revalue_boss_union_apart_to_its_parting pairs its checks to another count at each ε
status: open
opened: 2026-12-24
---

**What happens.** `editor-core::all
revalue_corpus::revalue_boss_union_apart_to_its_parting` (slow set) reads off
its pin on main `ded4864b58`, at every ε, and the number of checks it pairs is
not the same at each:

| ε | read (choices, checks) | pinned |
|---|---|---|
| 1e-6 | (3014, 6231) | (3020, 2607) |
| 1e-9 | (3014, 2211) | (3020, 2607) |
| 1.37e-12 | (3014, 2304) | (3020, 2607) |

The numbers are the same with and without the contact reader's re-valuing
decisions (`work/embedsmooth/revalue-declared-tangency-reads-a-contacts-touch-that-does-not-re-value.md`).
Nothing is laundered before the parting, and the parting is the pinned one.

**The choices, understood.** Against `8dc1c6c98e`, where the row passed at
(2955, 2540): 24 fewer `SectionLimbRead::HullSup`, 18 more
`EndRunRead::At`, 65 more `SessionBoxRead::StoredReach` (in the pin already).
The first is PR 10346's and the second PR 9793's by the commits that touch
them; neither merge was run by itself.

**The checks, not.** They pair up to their first difference, and that now is a
margin at a zero: at 1e-9 and at 1.37e-12 a `PeriodRow::NearMark` of
`-8.9e-16` at `p0` against `8.9e-16` and `0` at `p1`, at 1e-6 a
`topo::LoopRead::Side` of 0 against `3.5e-5`. So where they stop depends on
the step, and at the two finer ε on its own bits, and `holds_until_parting`'s doc, which says the checks
paired are one pin for every ε row, is not true of this row. Which merge moved
it is not bisected: the count was 2544 at every ε on `509263778ac`.

**Moved again on 2026-12-24**, by what main merged between `bece6ee156` and
`23fc279328`, not bisected: (3014, 2613) at 1e-6, (3014, 2211) at 1e-9 and
(3014, 2381) at 1.37e-12. In the same range
`revalue_plate_param_apart_to_its_parting` went from 6545 checks to 5433, at
all three ε, with its decisions unmoved at 4471; it is pinned at the new count.
So that pin holds across ε and still moves with merges that touch neither
document, which the choice below has to answer too.

**What to decide.** Re-pinning is not enough: the pin's promise has to change
(a count for each ε row, or a floor) or the checks have to pair past a tie of
rounding.

`RUST_MIN_STACK=8388608 cargo nextest run --profile ci -p editor-core --ignore-default-filter -E 'test(=revalue_corpus::revalue_boss_union_apart_to_its_parting)'`
