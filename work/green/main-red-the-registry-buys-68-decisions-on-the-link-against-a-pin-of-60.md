---
id: main-red-the-registry-buys-68-decisions-on-the-link-against-a-pin-of-60
kind: issue
title: main red: editor-core m10_9_pins_interval::m10_9_what_the_registry_buys reads 68 decisions bought on r2_link against a pin of 60 (slow set)
status: open
opened: 2026-11-24
priority: P1
cost: E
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

**PR 7262.** With the PR applied the bracket reads **56**:

> SymCounts { symbolic: 1318, numeric: 1567, frozen: 686 } vs
> SymCounts { symbolic: 1262, numeric: 1623, frozen: 686 }

A reading levered at a wedge's reach is decided at both bounds of the
reach (`geom_brep::decide_at_reach`). A Zero at the bound from below is
asked again at the bound from above, and that cover is checked against
the points (`geom_brep::checked_above`, `"reach_inversion"`).

On the bracket the PR adds 16 decisions to each replay. Both replays
still certify, and decide the same number of decisions as each other.
How the 16 split:

| replay | symbolic | numeric |
|---|---|---|
| shipped, door open | 14 | 2 |
| door shut | 7 | 9 |

So the door discharges 7 of the 16. The door's count of the bracket's
other decisions is the 49 it was. The 16 are read from the columns'
differences, not traced decision by decision.

**When the PR lands, 49 becomes 56.** Re-cut the pin at 56, with the
1-decision fall from 50 to 49 that main carries before it still owed
here.
