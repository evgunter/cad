---
id: main-red-the-registry-buys-68-decisions-on-the-link-against-a-pin-of-60
kind: issue
title: main red: editor-core m10_9_pins_interval::m10_9_what_the_registry_buys reads 68 decisions bought on r2_link against a pin of 60 (slow set)
status: closed
opened: 2026-11-24
priority: P1
cost: E
closed: 2026-12-03
pr: 8086
---



Found by the BOXFINISH one-plane lane (`boxfinish/one-plane`,
2026-11-24) running the symbolic pins its change could have moved. No
open row held it: `work/shell/main-red-three-m10-interval-pins-moved-at-5728.md`
holds an older move of the same row (the link's door-shut refusal).

**Measured** on main `e0ec409b2` (the lane's tree after merging main,
with main's `geom-brep/src/plane_eq.rs` and `carrier_eq.rs` restored),
default ε, the gate's profile:
`cargo nextest run -p editor-core --test all --ignore-default-filter m10_9_what_the_registry_buys`
fails at `crates/editor-core/tests/m10_9_pins_interval.rs`'s closing
assert:

> at eps=1e-9, what the registry buys moved: r2_link: the door
> discharges Some(68) decisions, measured 60: SymCounts { symbolic: 801,
> registrations_refused: 0, numeric: 929, retried: 0, frozen: 1493 } vs
> SymCounts { symbolic: 733, registrations_refused: 0, numeric: 997,
> retried: 0, frozen: 1493 }

The same counts, to the decision, with the lane's change applied, so
the one-plane reading does not reach it. The other documents of the
row read their pins. Not run on the lane's first base `dc21cb117`, and
not bisected: which merge moved the eight decisions is not known.
`sym11_exact_channel_rows`, `m10_9_the_pad_at_both_rule_f_dials`,
`m10_sym_profile_interval` and `sym_9_retry_interval` pass on the same
tree.

**Done when** the row is green: the pin re-cut with the merge that
moved it named, or the move shown to be a defect and held by its own
row.

Signed: (BOXFINISH one-plane lane)

## On main `82e3e4aff6`, and what PR 7262 moves

**Main.** Measured on main `82e3e4aff6` at the default ε by the
turn-lever lane (`oneround/turn-lever`, PR 7262). The link now reads its
pin. The red is the bracket:

> r2_filleted_bracket: the door discharges Some(49) decisions, measured
> 50: SymCounts { symbolic: 1304, numeric: 1565, frozen: 373 } vs
> SymCounts { symbolic: 1255, numeric: 1614, frozen: 373 }

Main `f8553c3ebf` reads the same: 49 against 50, the replays' counts as
quoted.

**PR 7262.** With the PR applied (its fix head, 2026-12-01) the bracket reads
**56**, the same at ε 1e-6, 1e-9 and 1e-12, and 56 again at the default ε
with main `f8553c3ebf` merged in:

> SymCounts { symbolic: 1318, numeric: 1579, frozen: 373 } vs
> SymCounts { symbolic: 1262, numeric: 1635, frozen: 373 }

A reading levered at a wedge's reach is decided at both bounds of the reach
(`geom_brep::decide_at_reach`). A Zero at the bound from below is asked again
at the bound from above. On the bracket that bound is the fold's curvature
arm, which sets the reach (`geom_brep::REACH_FOLD_BINDS`, one numeric reading
each), so no cover is read and no form newly freezes.

The PR adds 28 decisions to each replay: the bracket's 14 `dihedral_wedge`
Zeros, each asked again, and their 14 `reach_fold_binds` readings. Both
replays still certify, and decide the same number of decisions as each other.

| replay | symbolic | numeric |
|---|---|---|
| shipped, door open | 14 | 14 |
| door shut | 7 | 21 |

So the door discharges 7 of the 14 Zeros asked again, as it discharged 7 of
the same 14 once before. Its count of the bracket's other decisions is the 49
it was. Reviewer r1 traced the earlier head's 14 Zeros decision by decision
(`oneround/turn-lever-review-r1`, C12). On this head the split is read from
the columns.

**When the PR lands, 49 becomes 56.** Re-cut the pin at 56, with the
1-decision fall from 50 to 49 that main carries before it still owed here.

## Closed (GREEN, lane `green-p1-batch-a`, PR 8086)

Held. The link's 68 against 60 is gone at the default ε. What the row
reads now is the filleted bracket, one decision past its pin of 50: 51 at
the default ε (GREEN's probe run 47051226843) and at 1e-6 (probe run
47089951975). The nightly of 2026-12-02 read 49 at 1e-6. No merge is named for any of these moves, so
nothing is re-pinned. `m10_9_what_the_registry_buys` runs its body
(`what_the_registry_buys`) under `test_utils::pinned_red::row`, pinned at
every ε row to that text: 1e-12 reads the same 51 (probe run 47094980035).

Filed on SYM, P1:
`work/sym/the-filleted-brackets-registry-count-drifts-one-decision-either-side-of-its-pin`.

## 2026-12-04: PR 7262 with main `24b343e9ce` merged in

Main pins this row red at 51 against 50 at every ε row. With PR 7262
merged in, the bracket's door discharges **58** at ε 1e-6, 1e-9 and
1e-12: main's 51 and the 7 of the bracket's 14 `dihedral_wedge` Zeros,
asked again at the bound from above, that the door discharges (as traced
above). The PR re-pins the stop text at 58 and moves nothing else.
